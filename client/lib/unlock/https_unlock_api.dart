import 'dart:convert';
import 'dart:io';

import '../link/device_identity.dart';
import '../link/pinned_client.dart';
import '../link/runner_connection.dart';
import '../link/self_signed_certificate.dart';
import 'unlock_api.dart';

const _connectTimeout = Duration(seconds: 10);

/// Used when a Retry-After header is missing or not a number of seconds.
const _defaultRetryAfter = Duration(seconds: 1);

/// [UnlockApi] over HTTPS to port 7443, with this device's certificate and the runner's
/// pinned fingerprint, which the unlock service shares.
class HttpsUnlockApi implements UnlockApi {
  const HttpsUnlockApi({required this.address, required this.identity, this.port = unlockPort});

  final RunnerAddress address;
  final DeviceIdentity identity;

  /// SPEC 2's port; another only in tests.
  final int port;

  @override
  Future<UnlockState> state() async {
    final answer = await _call('GET', ['state']);
    answer.expect(HttpStatus.ok);
    final body = answer.object();
    return UnlockState(
      state: _lockState(body.text('state')),
      failedAttempts: [
        for (final attempt in body.list('failed_attempts'))
          FailedAttempt(device: attempt.text('device'), at: attempt.time('at')),
      ],
      warning: body.optionalText('warning'),
    );
  }

  @override
  Future<UnlockOutcome> unlock(String passphrase) async {
    final answer = await _call('POST', ['unlock'], body: {'passphrase': passphrase});
    return switch (answer.status) {
      HttpStatus.ok => Unlocked(warning: answer.object().optionalText('warning')),
      HttpStatus.forbidden => WrongPassphrase(nextTryIn: answer.retryAfter),
      HttpStatus.conflict => const AlreadyUnlocking(),
      HttpStatus.tooManyRequests => MustWait(nextTryIn: answer.retryAfter),
      HttpStatus.internalServerError => UnlockFailed(reason: answer.error ?? 'The server could not unlock AIO.'),
      _ => throw answer.refused(),
    };
  }

  @override
  Future<List<PairedDevice>> devices() async {
    final answer = await _call('GET', ['devices']);
    answer.expect(HttpStatus.ok);
    return [
      for (final device in answer.object().list('devices'))
        PairedDevice(
          name: device.text('name'),
          fingerprint: device.text('fingerprint'),
          state: _deviceState(device.text('state')),
          added: device.time('added'),
        ),
    ];
  }

  @override
  Future<PairCode> newPairCode() async {
    final answer = await _call('POST', ['pair-code']);
    answer.expect(HttpStatus.ok);
    final body = answer.object();
    return PairCode(code: body.text('code'), expiresAt: body.time('expires_at'));
  }

  @override
  Future<PairCodeStatus> pairCodeStatus(String code) async {
    final answer = await _call('GET', ['pair-code', code]);
    if (answer.status == HttpStatus.notFound) return const PairCodeExpired();
    answer.expect(HttpStatus.ok);
    final body = answer.object();
    return switch (body.text('state')) {
      'open' => const PairCodeOpen(),
      'paired' => PairCodePaired(
        name: body.object('device').text('name'),
        fingerprint: body.object('device').text('fingerprint'),
      ),
      'expired' => const PairCodeExpired(),
      final other => throw MalformedAnswer('unknown pair-code state "$other"'),
    };
  }

  @override
  Future<void> confirm(String fingerprint) async =>
      (await _call('POST', ['devices', fingerprint, 'confirm'])).expect(HttpStatus.ok);

  @override
  Future<void> remove(String fingerprint) async =>
      (await _call('DELETE', ['devices', fingerprint])).expect(HttpStatus.noContent);

  Future<_Answer> _call(String method, List<String> path, {Map<String, Object?>? body}) {
    var isPinRefused = false;
    final client = pinnedHttpClient(identity, address.fingerprint, onPinRefused: () => isPinRefused = true);
    final uri = Uri(scheme: 'https', host: address.host, port: port, pathSegments: ['v1', ...path]);
    return _exchange(client, method, uri, body: body, isPinRefused: () => isPinRefused);
  }
}

/// [PairingApi] over HTTPS to port 7444.
class HttpsPairingApi implements PairingApi {
  const HttpsPairingApi({required this.identity, this.port = pairingPort});

  final DeviceIdentity identity;

  /// SPEC 2's port; another only in tests.
  final int port;

  @override
  Future<String> serverFingerprint(String host) async {
    String? fingerprint;
    try {
      final socket = await SecureSocket.connect(
        host,
        port,
        context: deviceSecurityContext(identity),
        timeout: _connectTimeout,
        // Any certificate is let through only to read its fingerprint; nothing is sent
        // before the user has compared it with the console.
        onBadCertificate: (certificate) {
          fingerprint = certificateFingerprint(certificate.der);
          return true;
        },
      );
      socket.destroy();
    } on IOException {
      throw const ServiceUnreachable();
    }
    final reached = fingerprint;
    if (reached == null) throw const MalformedAnswer('the server showed no certificate');
    return reached;
  }

  @override
  Future<void> pair({
    required String host,
    required String fingerprint,
    required String code,
    required String name,
  }) async {
    var isPinRefused = false;
    final client = pinnedHttpClient(identity, fingerprint, onPinRefused: () => isPinRefused = true);
    final uri = Uri(scheme: 'https', host: host, port: port, path: '/v1/pair');
    final answer = await _exchange(
      client,
      'POST',
      uri,
      body: {'code': code, 'name': name},
      isPinRefused: () => isPinRefused,
    );
    answer.expect(HttpStatus.ok);
  }
}

/// One request and its whole answer. The service closes the connection after each answer,
/// so the client is closed with it.
Future<_Answer> _exchange(
  HttpClient client,
  String method,
  Uri uri, {
  Map<String, Object?>? body,
  required bool Function() isPinRefused,
}) async {
  client.connectionTimeout = _connectTimeout;
  try {
    final request = await client.openUrl(method, uri);
    if (body != null) {
      request.headers.contentType = ContentType.json;
      request.write(jsonEncode(body));
    }
    final response = await request.close();
    final text = await response.transform(utf8.decoder).join();
    return _Answer(response.statusCode, text, response.headers.value('retry-after'));
  } on SocketException {
    throw const ServiceUnreachable();
  } on HandshakeException {
    throw isPinRefused() ? const WrongServer() : const DeviceNotPaired();
  } on TlsException {
    throw const DeviceNotPaired();
  } on HttpException {
    // A server that refuses the client certificate under TLS 1.3 does so after the client's
    // side of the handshake is done, so the client only sees the connection close.
    throw const DeviceNotPaired();
  } finally {
    client.close(force: true);
  }
}

class _Answer {
  _Answer(this.status, this.body, this._retryAfter);

  final int status;
  final String body;
  final String? _retryAfter;

  Duration get retryAfter {
    final seconds = int.tryParse(_retryAfter?.trim() ?? '');
    return seconds == null ? _defaultRetryAfter : Duration(seconds: seconds);
  }

  /// The service's `{"error"}` text, if the body has one.
  String? get error {
    try {
      return object().optionalText('error');
    } on MalformedAnswer {
      return null;
    }
  }

  void expect(int expected) {
    if (status != expected) throw refused();
  }

  ServiceRefused refused() => ServiceRefused(status, error);

  _Json object() {
    try {
      final decoded = jsonDecode(body);
      if (decoded is Map<String, dynamic>) return _Json(decoded);
    } on FormatException {
      // Reported below with the rest.
    }
    throw const MalformedAnswer('the body is not a JSON object');
  }
}

/// Typed reads from an answer's JSON object; a missing or mistyped field is a
/// [MalformedAnswer].
extension type _Json(Map<String, dynamic> fields) {
  String text(String name) => _field<String>(name);

  String? optionalText(String name) => fields[name] == null ? null : _field<String>(name);

  DateTime time(String name) {
    final parsed = DateTime.tryParse(text(name));
    if (parsed == null) throw MalformedAnswer('"$name" is not a time');
    return parsed;
  }

  _Json object(String name) => _Json(_field<Map<String, dynamic>>(name));

  List<_Json> list(String name) => [
    for (final item in _field<List<dynamic>>(name))
      if (item is Map<String, dynamic>) _Json(item) else throw MalformedAnswer('"$name" holds a non-object'),
  ];

  T _field<T>(String name) {
    final value = fields[name];
    if (value is T) return value;
    throw MalformedAnswer('"$name" is missing or not a ${T.toString()}');
  }
}

UnlockPhase _lockState(String state) => switch (state) {
  'locked' => UnlockPhase.locked,
  'unlocking' => UnlockPhase.unlocking,
  'unlocked' => UnlockPhase.unlocked,
  _ => throw MalformedAnswer('unknown lock state "$state"'),
};

DeviceState _deviceState(String state) => switch (state) {
  'active' => DeviceState.active,
  'waiting' => DeviceState.waiting,
  _ => throw MalformedAnswer('unknown device state "$state"'),
};
