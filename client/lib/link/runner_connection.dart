import 'dart:convert';
import 'dart:io';

import 'device_identity.dart';
import 'self_signed_certificate.dart';

/// SPEC 4's keep-alive: a WebSocket ping every 30 s from the client.
const pingInterval = Duration(seconds: 30);

/// One open connection to the runner: text frames in and out. [incoming] ends when the
/// connection drops.
abstract interface class RunnerConnection {
  Stream<String> get incoming;

  void send(String frame);

  Future<void> close();
}

/// Where the runner is (host:port) and the fingerprint of its certificate, as the user typed
/// them on first start (server_settings.dart).
class RunnerAddress {
  const RunnerAddress({required this.server, required this.fingerprint});

  final String server;
  final String fingerprint;

  Uri get webSocketUri => Uri.parse('wss://$server/v1/ws');
}

/// Opens the WebSocket over mutual TLS: this device shows [identity]'s certificate, and
/// the runner is accepted only by its pinned fingerprint.
Future<RunnerConnection> connectToRunner(RunnerAddress address, DeviceIdentity identity) async {
  // No trusted roots: every server certificate then fails normal verification and reaches
  // the pin check, so a certificate some public authority signed is never accepted by itself.
  final context = SecurityContext(withTrustedRoots: false)
    ..useCertificateChainBytes(utf8.encode(identity.certificatePem))
    ..usePrivateKeyBytes(utf8.encode(identity.privateKeyPem));
  final client = HttpClient(context: context)
    ..badCertificateCallback = (certificate, host, port) =>
        certificateFingerprint(certificate.der) == address.fingerprint.toLowerCase();
  final socket = await WebSocket.connect(address.webSocketUri.toString(), customClient: client);
  socket.pingInterval = pingInterval;
  return _WebSocketConnection(socket);
}

class _WebSocketConnection implements RunnerConnection {
  _WebSocketConnection(this._socket);

  final WebSocket _socket;

  @override
  Stream<String> get incoming => _socket.where((frame) => frame is String).cast<String>();

  @override
  void send(String frame) => _socket.add(frame);

  @override
  Future<void> close() => _socket.close();
}
