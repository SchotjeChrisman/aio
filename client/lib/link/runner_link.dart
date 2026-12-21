import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'package:flutter/foundation.dart';

import '../protocol/link.g.dart';
import 'runner_connection.dart';

const clientVersion = '0.1.0';
const protocolMajor = 1;
const catalogVersion = 1;

const _firstRetryDelay = Duration(seconds: 1);
const _longestRetryDelay = Duration(seconds: 60);

enum LinkPhase {
  /// Connecting, with no failed attempt since the last connection.
  connecting,
  connected,

  /// The last attempt failed; the next one waits out the backoff.
  unreachable,

  /// The runner speaks another protocol major: the client must be updated.
  refused,
}

/// Keeps one connection to the runner: says `hello` on every connect, reconnects with
/// backoff, and turns frames into the generated link messages.
class RunnerLink {
  RunnerLink({required this.connect});

  final Future<RunnerConnection> Function() connect;

  final phase = ValueNotifier(LinkPhase.connecting);
  final _messages = StreamController<Object>.broadcast();
  RunnerConnection? _connection;
  StreamSubscription<String>? _incoming;
  Timer? _retryTimer;
  var _retryDelay = _firstRetryDelay;
  var _isStopped = false;

  /// Counts attempts, so one that [reconnect] has replaced can tell when it finishes.
  var _latestAttempt = 0;

  /// The runner's messages, each one of link.g.dart's message classes.
  Stream<Object> get messages => _messages.stream;

  void start() => unawaited(_attempt());

  /// Tries again now instead of waiting out the backoff.
  void retryNow() {
    if (phase.value != LinkPhase.unreachable) return;
    _retryTimer?.cancel();
    _retryDelay = _firstRetryDelay;
    phase.value = LinkPhase.connecting;
    unawaited(_attempt());
  }

  /// Drops the connection or attempt under way and connects again now, after the runner's
  /// address changed.
  void reconnect() {
    if (_isStopped) return;
    _retryTimer?.cancel();
    _retryDelay = _firstRetryDelay;
    unawaited(_incoming?.cancel());
    _incoming = null;
    unawaited(_connection?.close());
    _connection = null;
    phase.value = LinkPhase.connecting;
    unawaited(_attempt());
  }

  /// Sends [message] (with its `type`) if connected; false when it could not be sent.
  bool send(String type, Map<String, dynamic> message) {
    final connection = _connection;
    if (connection == null || phase.value != LinkPhase.connected) return false;
    connection.send(jsonEncode({'type': type, ...message}));
    return true;
  }

  /// Closes the link for good; nothing waits on the connection's end.
  void stop() {
    _isStopped = true;
    _retryTimer?.cancel();
    unawaited(_incoming?.cancel());
    unawaited(_connection?.close());
    unawaited(_messages.close());
  }

  Future<void> _attempt() async {
    final attempt = ++_latestAttempt;
    final RunnerConnection connection;
    try {
      connection = await connect();
    } on IOException catch (error) {
      if (attempt != _latestAttempt) return;
      // The type says enough (refused, TLS, no route); the message may hold the address.
      debugPrint('runner link: connecting failed (${error.runtimeType})');
      _scheduleRetry();
      return;
    }
    if (_isStopped || attempt != _latestAttempt) {
      await connection.close();
      return;
    }
    _connection = connection;
    _incoming = connection.incoming.listen(_receive, onDone: _dropped, onError: (Object _) => _dropped());
    final hello = HelloMessage(catalog: catalogVersion, clientVersion: clientVersion, protocol: protocolMajor, saved: []);
    connection.send(jsonEncode({'type': 'hello', ...hello.toJson()}));
  }

  void _receive(String frame) {
    final message = decodeRunnerMessage(frame);
    if (message == null) return;
    if (message is WelcomeMessage) _welcomed(message);
    _messages.add(message);
  }

  void _welcomed(WelcomeMessage welcome) {
    if (welcome.refused ?? false) {
      phase.value = LinkPhase.refused;
      _isStopped = true;
      unawaited(_connection?.close());
      return;
    }
    _retryDelay = _firstRetryDelay;
    phase.value = LinkPhase.connected;
  }

  void _dropped() {
    _connection = null;
    unawaited(_incoming?.cancel());
    _incoming = null;
    if (_isStopped) return;
    if (phase.value == LinkPhase.connected) {
      phase.value = LinkPhase.connecting;
      unawaited(_attempt());
      return;
    }
    _scheduleRetry();
  }

  void _scheduleRetry() {
    if (_isStopped) return;
    phase.value = LinkPhase.unreachable;
    _retryTimer = Timer(_retryDelay, () => unawaited(_attempt()));
    _retryDelay = Duration(milliseconds: min(_retryDelay.inMilliseconds * 2, _longestRetryDelay.inMilliseconds));
  }
}

/// One runner frame as its link.g.dart message, or null for a frame this client cannot
/// read. Frames come from the network, so a bad one is logged by its type and dropped.
Object? decodeRunnerMessage(String frame) {
  try {
    final json = jsonDecode(frame);
    if (json is! Map<String, dynamic>) throw const FormatException('a message is a JSON object');
    final type = json['type'];
    final message = switch (type) {
      'welcome' => WelcomeMessage.fromJson(json),
      'apps' => AppsMessage.fromJson(json),
      'screen' => ScreenMessage.fromJson(json),
      'patch' => PatchMessage.fromJson(json),
      'result' => ResultMessage.fromJson(json),
      'needs_user' => NeedsUserMessage.fromJson(json),
      _ => null,
    };
    if (message == null) debugPrint('runner link: ignored a message of unknown type "$type"');
    return message;
  } on FormatException catch (error) {
    debugPrint('runner link: dropped a frame that is not JSON (${error.message})');
  } on TypeError {
    debugPrint('runner link: dropped a message whose fields do not match link.g.dart');
  }
  return null;
}
