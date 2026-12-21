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
import 'outbox/device_data_key.dart';
import 'outbox/outbox_file.dart';
import 'outbox/outbox_store.dart';
import 'session/client_session.dart';
import 'shell/client_app.dart';
import 'unlock/https_unlock_api.dart';

/// The macOS data protection keychain needs a keychain-access-groups entitlement, and so a
/// provisioning profile, which the unsigned CI build has none of; the login keychain needs
/// neither. mOptions applies on macOS only.
const _storage = FlutterSecureStorage(mOptions: MacOsOptions(usesDataProtectionKeychain: false));

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  final now = DateTime.now();
  final identity = await loadOrCreateDeviceIdentity(_storage, now: now);
  var address = await loadRunnerAddress(_storage);
  // The link connects only once an address is known, so the closure never sees null.
  final link = RunnerLink(connect: () => connectToRunner(address!, identity));
  final random = Random.secure();
  final dataKey = await loadOrCreateDeviceDataKey(_storage, random: random);
  final session = ClientSession(
    link: link,
    newActionId: () => uuidV7(now: DateTime.now(), random: random),
    outboxStore: SqliteOutboxStore.open(outboxFile().path, dataKey),
  );
  await session.loadOutbox();

  Future<void> saveAddress(RunnerAddress paired) async {
    await saveRunnerAddress(_storage, paired);
    address = paired;
    link.reconnect();
  }

  if (address != null) link.start();
  runApp(
    ClientApp(
      session: session,
      device: DeviceFacts(fingerprint: identity.fingerprint, name: Platform.localHostname),
      address: address,
      onSaveAddress: saveAddress,
      unlockApiFor: (address) => HttpsUnlockApi(address: address, identity: identity),
      pairing: HttpsPairingApi(identity: identity),
    ),
  );
}
