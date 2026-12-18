import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'package:aio_client/link/device_identity.dart';
import 'package:aio_client/link/runner_connection.dart';
import 'package:aio_client/link/self_signed_certificate.dart';
import 'package:flutter_test/flutter_test.dart';

/// A stand-in for the runner's TLS: `openssl s_server` on TLS 1.3, asking for a client
/// certificate and offering ed25519 for it, as rustls does. Dart's own TLS server cannot
/// stand in: it offers no ed25519 to sign the client certificate with. The server's
/// certificate is ECDSA because Dart's TLS client accepts no Ed25519 server certificate.
class StandInRunner {
  StandInRunner._(this._process, this.port, this.fingerprint);

  final Process _process;
  final int port;
  final String fingerprint;
  final _output = StringBuffer();

  /// What s_server printed: the client certificate's subject shows up here.
  String get output => _output.toString();

  static Future<StandInRunner> start(Directory folder) async {
    final certificate = '${folder.path}/runner.crt';
    final key = '${folder.path}/runner.key';
    final made = await Process.run('openssl', [
      'req', '-x509', '-newkey', 'ec', '-pkeyopt', 'ec_paramgen_curve:P-256', '-nodes', //
      '-keyout', key, '-out', certificate, '-days', '1', '-subj', '/CN=localhost',
    ]);
    expect(made.exitCode, 0, reason: '${made.stderr}');
    final port = await _freePort();
    final process = await Process.start('openssl', [
      's_server', '-tls1_3', '-accept', '$port', '-cert', certificate, '-key', key, '-Verify', '1', '-www', //
    ]);
    final runner = StandInRunner._(process, port, certificateFingerprint(pemDecode(File(certificate).readAsStringSync())));
    final accepting = Completer<void>();
    for (final stream in [process.stdout, process.stderr]) {
      stream.transform(utf8.decoder).listen((text) {
        runner._output.write(text);
        if (text.contains('ACCEPT') && !accepting.isCompleted) accepting.complete();
      });
    }
    await accepting.future.timeout(const Duration(seconds: 10));
    return runner;
  }

  void stop() => _process.kill();

  static Future<int> _freePort() async {
    final socket = await ServerSocket.bind(InternetAddress.loopbackIPv4, 0);
    final port = socket.port;
    await socket.close();
    return port;
  }
}

void main() {
  late Directory folder;
  late DeviceIdentity device;
  late StandInRunner runner;

  setUpAll(() async {
    // The test binding answers every HttpClient with 400; this test needs real sockets.
    HttpOverrides.global = null;
    folder = await Directory.systemTemp.createTemp('aio-tls-test');
    device = await createDeviceIdentity(now: DateTime.now(), random: Random(11));
    runner = await StandInRunner.start(folder);
  });

  tearDownAll(() async {
    runner.stop();
    await folder.delete(recursive: true);
  });

  RunnerAddress addressWith(String fingerprint) => RunnerAddress(server: 'localhost:${runner.port}', fingerprint: fingerprint);

  test('completes mutual TLS with the pinned runner, showing the Ed25519 device certificate', () async {
    // s_server answers HTTP, not WebSocket, so getting as far as the upgrade proves the
    // TLS handshake, client certificate included, went through.
    await expectLater(connectToRunner(addressWith(runner.fingerprint), device), throwsA(isA<WebSocketException>()));
    expect(runner.output, contains('CN=AIO device'));
  });

  test('takes the pin in upper case too', () async {
    await expectLater(
      connectToRunner(addressWith(runner.fingerprint.toUpperCase()), device),
      throwsA(isA<WebSocketException>()),
    );
  });

  test('refuses a runner whose certificate is not the pinned one', () async {
    final stranger = await createDeviceIdentity(now: DateTime.now(), random: Random(13));
    await expectLater(connectToRunner(addressWith(stranger.fingerprint), device), throwsA(isA<HandshakeException>()));
  });
}
