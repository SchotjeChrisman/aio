import 'dart:io';

import 'device_identity.dart';
import 'pinned_client.dart';

/// SPEC 4's keep-alive: a WebSocket ping every 30 s from the client.
const pingInterval = Duration(seconds: 30);

/// One open connection to the runner: text frames in and out. [incoming] ends when the
/// connection drops.
abstract interface class RunnerConnection {
  Stream<String> get incoming;

  void send(String frame);

  Future<void> close();
}

/// Where the runner is (host:port) and the fingerprint of its certificate, as pairing found
/// them on first start. The unlock service serves the same certificate on the same host.
class RunnerAddress {
  const RunnerAddress({required this.server, required this.fingerprint});

  final String server;
  final String fingerprint;

  Uri get webSocketUri => Uri.parse('wss://$server/v1/ws');

  String get host => hostOf(server);
}

/// The host of a host:port, an IPv6 address without its brackets, as Uri and sockets take it.
String hostOf(String server) => server.substring(0, server.lastIndexOf(':')).replaceAll(RegExp(r'^\[|\]$'), '');

/// Opens the WebSocket over mutual TLS: this device shows [identity]'s certificate, and
/// the runner is accepted only by its pinned fingerprint.
Future<RunnerConnection> connectToRunner(RunnerAddress address, DeviceIdentity identity) async {
  final client = pinnedHttpClient(identity, address.fingerprint);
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
