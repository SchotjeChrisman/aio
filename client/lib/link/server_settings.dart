import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import 'runner_connection.dart';

const _serverEntry = 'runner_server';
const _fingerprintEntry = 'runner_fingerprint';
const _highestPort = 65535;

/// A host name, an IPv4 address or a bracketed IPv6 address, then a port.
final _serverPattern = RegExp(r'^([A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.?|\[[0-9A-Fa-f:.]+\]):(\d{1,5})$');
final _fingerprintSeparators = RegExp(r'[\s:]');
final _fingerprintPattern = RegExp(r'^[0-9a-f]{64}$');

/// The runner's address kept in the secure store, beside the device key; null until the user
/// has typed one.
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

/// [typed] as host:port, or null when it is not one.
String? parseServer(String typed) {
  final match = _serverPattern.firstMatch(typed.trim());
  if (match == null) return null;
  final port = int.parse(match.group(2)!);
  if (port < 1 || port > _highestPort) return null;
  return '${match.group(1)}:$port';
}

/// [typed] as 64 lower-case hex characters, or null. Upper case, spaces and colons are
/// accepted because tools print fingerprints that way (openssl: `AB:CD:...`).
String? parseFingerprint(String typed) {
  final hex = typed.replaceAll(_fingerprintSeparators, '').toLowerCase();
  return _fingerprintPattern.hasMatch(hex) ? hex : null;
}
