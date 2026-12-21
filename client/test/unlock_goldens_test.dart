import 'package:aio_client/unlock/unlock_api.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'client_screens_test.dart' show draw;
import 'support/fake_unlock.dart';
import 'unlock_screens_test.dart' show Client, startLocked, startUnlockClient, typeServerAndCode;

/// Local times, so the goldens show the same clock in every time zone.
final _morning = DateTime(2026, 12, 21, 9, 30);
final _yesterday = DateTime(2026, 12, 20, 12);

Future<Client> _openDevices(WidgetTester tester) async {
  final client = await startUnlockClient(tester);
  client.unlock
    ..pairedDevices = [
      PairedDevice(name: 'desk', fingerprint: 'ab12cd34ef', state: DeviceState.active, added: _yesterday),
      PairedDevice(name: 'laptop', fingerprint: '99887766aa', state: DeviceState.active, added: _yesterday),
      PairedDevice(name: 'phone', fingerprint: phoneFingerprint, state: DeviceState.waiting, added: _morning),
    ]
    ..pairCode = PairCode(code: 'ABCDE23456', expiresAt: DateTime(2026, 12, 21, 10, 15));
  client.runner.welcome();
  await draw(tester);
  await tester.tap(find.text('Devices'));
  await draw(tester);
  return client;
}

/// Each screen of pairing, locked and Devices at the desktop size, in both themes.
final _screens = <String, Future<Client> Function(WidgetTester tester)>{
  'pairing_form': (tester) => startUnlockClient(tester, address: null),
  'pairing_compare': (tester) async {
    final client = await startUnlockClient(tester, address: null);
    await typeServerAndCode(tester, server: 'aio.home', code: 'ABCDE23456');
    return client;
  },
  'not_paired': (tester) async {
    final client = await startUnlockClient(tester, isRunnerReachable: false);
    client.unlock.stateFailure = const DeviceNotPaired();
    await tester.pump(const Duration(seconds: 30));
    await draw(tester);
    return client;
  },
  'locked': (tester) async {
    final client = await startLocked(
      tester,
      UnlockState(
        state: UnlockPhase.locked,
        failedAttempts: [
          FailedAttempt(device: 'phone', at: _morning),
          FailedAttempt(device: 'laptop', at: _morning.add(const Duration(minutes: 4))),
        ],
        warning: 'Less than 10 GB is free on the disk that holds the volume.',
      ),
    );
    client.unlock.unlockOutcomes.add(const WrongPassphrase(nextTryIn: Duration(seconds: 4)));
    await tester.enterText(find.byType(EditableText), 'not it');
    await tester.tap(find.text('Unlock'));
    await draw(tester);
    return client;
  },
  'devices': _openDevices,
  'add_device_code': (tester) async {
    final client = await _openDevices(tester);
    await tester.tap(find.text('Add device'));
    await draw(tester);
    return client;
  },
  'add_device_confirm': (tester) async {
    final client = await _openDevices(tester);
    await tester.tap(find.text('Add device'));
    await draw(tester);
    client.unlock.pairCodeAnswers.last.complete(const PairCodePaired(name: 'phone', fingerprint: phoneFingerprint));
    await draw(tester);
    return client;
  },
};

void main() {
  for (final MapEntry(key: name, value: show) in _screens.entries) {
    for (final brightness in Brightness.values) {
      testWidgets('$name in the ${brightness.name} theme', (tester) async {
        tester.platformDispatcher.platformBrightnessTestValue = brightness;
        addTearDown(tester.platformDispatcher.clearPlatformBrightnessTestValue);
        final client = await show(tester);
        await expectLater(find.byType(WidgetsApp), matchesGoldenFile('goldens/${name}_${brightness.name}.png'));
        // The link keeps retrying an unreachable runner; stopping it ends its timer.
        client.link.stop();
      });
    }
  }
}
