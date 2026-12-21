import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'package:aio_client/link/device_identity.dart';
import 'package:aio_client/link/runner_connection.dart';
import 'package:aio_client/link/self_signed_certificate.dart';
import 'package:aio_client/unlock/https_unlock_api.dart';
import 'package:aio_client/unlock/unlock_api.dart';
import 'package:flutter_test/flutter_test.dart';

/// What the stand-in service answers to one request.
typedef Reply = ({int status, Object? body, Map<String, String> headers});

Reply reply(int status, [Object? body, Map<String, String> headers = const {}]) =>
    (status: status, body: body, headers: headers);

/// A stand-in for the unlock service's HTTPS: Dart's own TLS server with an ECDSA
/// certificate (Dart's client takes no Ed25519 server certificate). It asks for no client
/// certificate, since Dart's server cannot check an Ed25519 one; refused certificates are
/// tried against openssl below.
class StandInService {
  StandInService._(this._server, this.fingerprint);

  final HttpServer _server;
  final String fingerprint;
  final requests = <({String method, String path, String? contentType, String body})>[];
  Reply Function(String method, String path) answer = (_, _) => reply(HttpStatus.notFound);

  int get port => _server.port;

  static Future<StandInService> start(Directory folder) async {
    final (:certificate, :key) = await makeServerCertificate(folder);
    final context = SecurityContext()
      ..useCertificateChain(certificate)
      ..usePrivateKey(key);
    final server = await HttpServer.bindSecure(InternetAddress.loopbackIPv4, 0, context);
    final service = StandInService._(server, certificateFingerprint(pemDecode(File(certificate).readAsStringSync())));
    server.listen(service._serve);
    return service;
  }

  Future<void> _serve(HttpRequest request) async {
    final body = await utf8.decoder.bind(request).join();
    requests.add((
      method: request.method,
      path: request.uri.path,
      contentType: request.headers.contentType?.mimeType,
      body: body,
    ));
    final answer = this.answer(request.method, request.uri.path);
    request.response.statusCode = answer.status;
    answer.headers.forEach(request.response.headers.set);
    if (answer.body != null) request.response.write(jsonEncode(answer.body));
    await request.response.close();
  }

  Future<void> stop() => _server.close(force: true);
}

Future<({String certificate, String key})> makeServerCertificate(Directory folder) async {
  final certificate = '${folder.path}/service.crt';
  final key = '${folder.path}/service.key';
  final made = await Process.run('openssl', [
    'req', '-x509', '-newkey', 'ec', '-pkeyopt', 'ec_paramgen_curve:P-256', '-nodes', //
    '-keyout', key, '-out', certificate, '-days', '1', '-subj', '/CN=localhost',
  ]);
  expect(made.exitCode, 0, reason: '${made.stderr}');
  return (certificate: certificate, key: key);
}

Future<int> freePort() async {
  final socket = await ServerSocket.bind(InternetAddress.loopbackIPv4, 0);
  final port = socket.port;
  await socket.close();
  return port;
}

void main() {
  late Directory folder;
  late DeviceIdentity device;
  late StandInService service;

  setUpAll(() async {
    // The test binding answers every HttpClient with 400; these tests need real sockets.
    HttpOverrides.global = null;
    folder = await Directory.systemTemp.createTemp('aio-unlock-api-test');
    device = await createDeviceIdentity(now: DateTime.now(), random: Random(17));
    service = await StandInService.start(folder);
  });

  tearDownAll(() async {
    await service.stop();
    await folder.delete(recursive: true);
  });

  setUp(() => service.requests.clear());

  HttpsUnlockApi api({String? fingerprint, int? port}) => HttpsUnlockApi(
    address: RunnerAddress(server: 'localhost:8443', fingerprint: fingerprint ?? service.fingerprint),
    identity: device,
    port: port ?? service.port,
  );

  group('the unlock service on 7443', () {
    test('reads the state with its failed attempts and warning', () async {
      service.answer = (_, _) => reply(200, {
        'state': 'locked',
        'failed_attempts': [
          {'device': 'phone', 'at': '2026-12-21T09:30:00Z'},
        ],
        'warning': 'Less than 10 GB free',
      });
      final state = await api().state();
      expect(service.requests.single.path, '/v1/state');
      expect(state.state, UnlockPhase.locked);
      expect(state.failedAttempts.single.device, 'phone');
      expect(state.failedAttempts.single.at, DateTime.utc(2026, 12, 21, 9, 30));
      expect(state.warning, 'Less than 10 GB free');
    });

    test('sends the passphrase as JSON and reads each unlock answer', () async {
      final answers = [
        reply(200, {'state': 'unlocked', 'warning': 'runner not ready'}),
        reply(403, {'error': 'wrong passphrase'}, {'retry-after': '4'}),
        reply(429, {'error': 'wait'}, {'retry-after': '120'}),
        reply(409, {'error': 'unlocking'}),
        reply(500, {'error': 'mount failed'}),
      ];
      service.answer = (_, _) => answers.removeAt(0);
      final outcome = await api().unlock('correct horse');
      expect((service.requests.single.method, service.requests.single.path), ('POST', '/v1/unlock'));
      expect(service.requests.single.contentType, 'application/json');
      expect(jsonDecode(service.requests.single.body), {'passphrase': 'correct horse'});
      expect((outcome as Unlocked).warning, 'runner not ready');
      expect((await api().unlock('x') as WrongPassphrase).nextTryIn, const Duration(seconds: 4));
      expect((await api().unlock('x') as MustWait).nextTryIn, const Duration(minutes: 2));
      expect(await api().unlock('x'), isA<AlreadyUnlocking>());
      expect((await api().unlock('x') as UnlockFailed).reason, 'mount failed');
    });

    test('lists the paired devices', () async {
      service.answer = (_, _) => reply(200, {
        'devices': [
          {'name': 'desk', 'fingerprint': 'ab12', 'state': 'active', 'added': '2026-12-20T12:00:00Z'},
          {'name': 'phone', 'fingerprint': 'cd34', 'state': 'waiting', 'added': '2026-12-21T08:00:00Z'},
        ],
      });
      final devices = await api().devices();
      expect(service.requests.single.path, '/v1/devices');
      expect(devices.map((device) => (device.name, device.state)), [
        ('desk', DeviceState.active),
        ('phone', DeviceState.waiting),
      ]);
    });

    test('asks for a pair code and reads each wait answer, 404 as expired', () async {
      final answers = [
        reply(200, {'code': 'ABCDE23456', 'expires_at': '2026-12-21T10:15:00Z', 'server_fingerprint': 'ff'}),
        reply(200, {'state': 'open'}),
        reply(200, {
          'state': 'paired',
          'device': {'name': 'phone', 'fingerprint': 'cd34'},
        }),
        reply(200, {'state': 'expired'}),
        reply(404, {'error': 'unknown code'}),
      ];
      service.answer = (_, _) => answers.removeAt(0);
      final code = await api().newPairCode();
      expect((code.code, code.expiresAt), ('ABCDE23456', DateTime.utc(2026, 12, 21, 10, 15)));
      expect(await api().pairCodeStatus('ABCDE23456'), isA<PairCodeOpen>());
      final paired = await api().pairCodeStatus('ABCDE23456') as PairCodePaired;
      expect((paired.name, paired.fingerprint), ('phone', 'cd34'));
      expect(await api().pairCodeStatus('ABCDE23456'), isA<PairCodeExpired>());
      expect(await api().pairCodeStatus('ABCDE23456'), isA<PairCodeExpired>());
      expect(service.requests.map((request) => '${request.method} ${request.path}'), [
        'POST /v1/pair-code',
        for (var i = 0; i < 4; i++) 'GET /v1/pair-code/ABCDE23456',
      ]);
    });

    test('confirms and removes a device by its fingerprint', () async {
      final answers = [
        reply(200, {'state': 'active'}),
        reply(204),
      ];
      service.answer = (_, _) => answers.removeAt(0);
      await api().confirm('cd34');
      await api().remove('cd34');
      expect(service.requests.map((request) => '${request.method} ${request.path}'), [
        'POST /v1/devices/cd34/confirm',
        'DELETE /v1/devices/cd34',
      ]);
    });

    test('an unknown device on remove is refused with the service error', () async {
      service.answer = (_, _) => reply(404, {'error': 'no such device'});
      await expectLater(
        api().remove('cd34'),
        throwsA(
          isA<ServiceRefused>().having((error) => (error.status, error.reason), 'status', (404, 'no such device')),
        ),
      );
    });

    test('a body that is not the API is a malformed answer', () async {
      for (final body in [
        'not json',
        {'state': 'asleep', 'failed_attempts': <Object>[]},
        {'state': 'locked'},
        {
          'state': 'locked',
          'failed_attempts': [
            {'device': 'phone', 'at': 'yesterday'},
          ],
        },
      ]) {
        service.answer = (_, _) => reply(200, body);
        await expectLater(api().state(), throwsA(isA<MalformedAnswer>()), reason: '$body');
      }
    });

    test('another server certificate than the pinned one is the wrong server', () async {
      final stranger = await createDeviceIdentity(now: DateTime.now(), random: Random(19));
      await expectLater(api(fingerprint: stranger.fingerprint).state(), throwsA(isA<WrongServer>()));
      expect(service.requests, isEmpty);
    });

    test('nothing listening is unreachable', () async {
      await expectLater(api(port: await freePort()).state(), throwsA(isA<ServiceUnreachable>()));
    });

    test('a service that refuses this device certificate means not paired', () async {
      // openssl checks client certificates against a CA file holding only its own
      // certificate, so it refuses the device's as the service refuses an unpaired one.
      final (:certificate, :key) = await makeServerCertificate(folder);
      final port = await freePort();
      final process = await Process.start('openssl', [
        's_server', '-tls1_3', '-accept', '$port', '-cert', certificate, '-key', key, //
        '-Verify', '1', '-verify_return_error', '-CAfile', certificate, '-www',
      ]);
      addTearDown(process.kill);
      final accepting = Completer<void>();
      process.stdout.transform(utf8.decoder).listen((text) {
        if (text.contains('ACCEPT') && !accepting.isCompleted) accepting.complete();
      });
      process.stderr.drain<void>();
      await accepting.future.timeout(const Duration(seconds: 10));
      final fingerprint = certificateFingerprint(pemDecode(File(certificate).readAsStringSync()));
      await expectLater(api(fingerprint: fingerprint, port: port).state(), throwsA(isA<DeviceNotPaired>()));
    });
  });

  group('pairing on 7444', () {
    HttpsPairingApi pairing({int? port}) => HttpsPairingApi(identity: device, port: port ?? service.port);

    test('reads the fingerprint of the certificate the server shows, sending nothing', () async {
      expect(await pairing().serverFingerprint('localhost'), service.fingerprint);
      expect(service.requests, isEmpty);
    });

    test('pairs with the code and name, pinned to the compared fingerprint', () async {
      service.answer = (_, _) => reply(200, {'state': 'waiting', 'fingerprint': device.fingerprint});
      await pairing().pair(host: 'localhost', fingerprint: service.fingerprint, code: 'ABCDE23456', name: 'desk');
      expect((service.requests.single.method, service.requests.single.path), ('POST', '/v1/pair'));
      expect(jsonDecode(service.requests.single.body), {'code': 'ABCDE23456', 'name': 'desk'});
    });

    test('a wrong code is refused with its status', () async {
      service.answer = (_, _) => reply(403, {'error': 'wrong code'});
      await expectLater(
        pairing().pair(host: 'localhost', fingerprint: service.fingerprint, code: 'ABCDE23456', name: 'desk'),
        throwsA(isA<ServiceRefused>().having((error) => error.status, 'status', 403)),
      );
    });

    test('no code open, so nothing listening, is unreachable', () async {
      await expectLater(
        pairing(port: await freePort()).serverFingerprint('localhost'),
        throwsA(isA<ServiceUnreachable>()),
      );
    });
  });
}
