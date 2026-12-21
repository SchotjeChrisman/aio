import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import 'runner_connection.dart';

const _serverEntry = 'runner_server';
const _fingerprintEntry = 'runner_fingerprint';
const _highestPort = 65535;

/// SPEC 4: the runner's port, when the user types a host alone.
const runnerPort = 8443;

/// A host name, an IPv4 address or a bracketed IPv6 address, then maybe a port.
final _serverPattern = RegExp(r'^([A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.?|\[[0-9A-Fa-f:.]+\])(?::(\d{1,5}))?$');

/// The runner's address kept in the secure store, beside the device key; null until this
/// device has paired.
Future<RunnerAddress?> loadRunnerAddress(FlutterSecureStorage storage) async {
  final server = await storage.read(key: _serverEntry);
  final fingerprint = await storage.read(key: _fingerprintEntry);
  if (server == null || fingerprint == null) return null;
  return RunnerAddress(server: server, fingerprint: fingerprint);
}

Future<void> saveRunnerAddress(FlutterSecureStorage storage, RunnerAddress address) async {
  await storage.write(key: _serverEntry, value: address.server);
  await storage.write(key: _fingerprintEntry, value: address.fingerprint);
}

/// [typed] as host:port, the port [runnerPort] when none is typed, or null when it is not
/// an address.
String? parseServer(String typed) {
  final match = _serverPattern.firstMatch(typed.trim());
  if (match == null) return null;
  final port = int.parse(match.group(2) ?? '$runnerPort');
  if (port < 1 || port > _highestPort) return null;
  return '${match.group(1)}:$port';
}
