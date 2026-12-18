import 'dart:async';
import 'dart:io';
import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import 'link/device_identity.dart';
import 'link/runner_connection.dart';
import 'link/runner_link.dart';
import 'link/server_settings.dart';
import 'link/uuid_v7.dart';
import 'session/client_session.dart';
import 'shell/client_app.dart';

/// Set in the secure store once a runner has let this device in; until then the client
/// starts on the setup screen.
const _linkedEntry = 'runner_linked';

/// The macOS data protection keychain needs a keychain-access-groups entitlement, and so a
/// provisioning profile, which the unsigned CI build has none of; the login keychain needs
/// neither. mOptions applies on macOS only.
const _storage = FlutterSecureStorage(mOptions: MacOsOptions(usesDataProtectionKeychain: false));

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  final now = DateTime.now();
  final identity = await loadOrCreateDeviceIdentity(_storage, now: now);
  final isFirstRun = await _storage.read(key: _linkedEntry) == null;
  var address = await loadRunnerAddress(_storage);
  // The link connects only once an address is known, so the closure never sees null.
  final link = RunnerLink(connect: () => connectToRunner(address!, identity));
  final random = Random.secure();
  final session = ClientSession(link: link, newActionId: () => uuidV7(now: DateTime.now(), random: random));
  link.phase.addListener(() {
    if (link.phase.value == LinkPhase.connected) unawaited(_storage.write(key: _linkedEntry, value: 'yes'));
  });

  Future<void> saveAddress(RunnerAddress typed) async {
    await saveRunnerAddress(_storage, typed);
    await _storage.delete(key: _linkedEntry);
    address = typed;
    link.reconnect();
  }

  if (address != null) link.start();
  runApp(
    ClientApp(
      session: session,
      device: DeviceFacts(fingerprint: identity.fingerprint, name: Platform.localHostname),
      isFirstRun: isFirstRun,
      address: address,
      onSaveAddress: saveAddress,
    ),
  );
}
