import 'package:aio_client/components/inputs/text_field.dart';
import 'package:aio_client/link/runner_connection.dart';
import 'package:aio_client/link/runner_link.dart';
import 'package:aio_client/session/client_session.dart';
import 'package:aio_client/shell/home_screen.dart';
import 'package:aio_client/unlock/lock_watch.dart';
import 'package:aio_client/unlock/pairing_text.dart';
import 'package:aio_client/unlock/unlock_api.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'client_screens_test.dart' show clientApp, draw;
import 'support/fake_runner.dart';
import 'support/fake_unlock.dart';

const _address = RunnerAddress(server: 'aio.dev.internal:8443', fingerprint: theServerFingerprint);

/// The editable text of the field labelled [label].
Finder field(String label) =>
    find.descendant(of: find.widgetWithText(AioTextField, label), matching: find.byType(EditableText));

typedef Client = ({
  FakeRunner runner,
  RunnerLink link,
  ClientSession session,
  FakeUnlockApi unlock,
  FakePairingApi pairing,
});

/// The client at desktop size. With no [address] it starts unpaired; what pairing saves
/// goes into [saved] and reconnects the link, as main.dart does.
Future<Client> startUnlockClient(
  WidgetTester tester, {
  RunnerAddress? address = _address,
  bool isRunnerReachable = true,
  List<RunnerAddress>? saved,
  Future<void> Function(RunnerAddress address)? onSaveAddress,
}) async {
  tester.view.physicalSize = const Size(1440, 900);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  final (:runner, :link, :session) = fakeSession();
  addTearDown(link.stop);
  runner.isReachable = isRunnerReachable;
  final unlock = FakeUnlockApi();
  final pairing = FakePairingApi();
  await tester.pumpWidget(
    clientApp(
      session,
      address: address,
      unlock: unlock,
      pairing: pairing,
      onSaveAddress:
          onSaveAddress ??
          (paired) async {
            saved?.add(paired);
            link.reconnect();
          },
    ),
  );
  if (address != null) link.start();
  await draw(tester);
  return (runner: runner, link: link, session: session, unlock: unlock, pairing: pairing);
}

/// A runner that does not answer while the unlock service says [state].
Future<Client> startLocked(WidgetTester tester, UnlockState state) async {
  final client = await startUnlockClient(tester, isRunnerReachable: false);
  client.unlock
    ..stateFailure = null
    ..currentState = state;
  await client.unlock.state();
  await _checkAgain(tester, client);
  return client;
}

/// Lets the 30 s poll run once and draws what it found.
Future<void> _checkAgain(WidgetTester tester, Client client) async {
  await tester.pump(statePollInterval);
  await draw(tester);
}

Future<void> typeServerAndCode(WidgetTester tester, {required String server, required String code}) async {
  await tester.enterText(field('Server'), server);
  await tester.enterText(field('Pairing code'), code);
  await tester.tap(find.text('Continue'));
  await draw(tester);
}

final _failedAt = DateTime.utc(2026, 12, 21, 9, 30);

void main() {
  group('pairing on first start', () {
    testWidgets('with no server kept asks for the server and a code, with no way back, and connects nowhere', (
      tester,
    ) async {
      final client = await startUnlockClient(tester, address: null);
      expect(find.text('Pair this device with AIO'), findsOneWidget);
      expect(field('Server'), findsOneWidget);
      expect(field('Pairing code'), findsOneWidget);
      expect(find.text('Cancel'), findsNothing);
      expect(client.runner.connections, isEmpty);
    });

    testWidgets('a bad server or code is marked on its field and nothing is reached', (tester) async {
      final client = await startUnlockClient(tester, address: null);
      await typeServerAndCode(tester, server: 'aio:8443/v1', code: 'ABC');
      expect(find.text('Type the server, like aio.dev.internal or 100.64.0.7.'), findsOneWidget);
      expect(find.text('A pairing code is 10 letters and digits.'), findsOneWidget);
      expect(client.pairing.reachedHosts, isEmpty);
    });

    testWidgets('shows the fingerprint it reached and pairs only after the user says it matches', (tester) async {
      final saved = <RunnerAddress>[];
      final client = await startUnlockClient(tester, address: null, saved: saved);
      await typeServerAndCode(tester, server: ' aio.home ', code: 'abcde-23456');
      expect(client.pairing.reachedHosts, ['aio.home']);
      expect(find.text('Is this your server?'), findsOneWidget);
      expect(find.text(groupedFingerprint(theServerFingerprint)), findsOneWidget);
      expect(client.pairing.pairings, isEmpty);

      await tester.tap(find.text('They match, pair'));
      await draw(tester);
      expect(client.pairing.pairings, [
        (host: 'aio.home', fingerprint: theServerFingerprint, code: 'ABCDE23456', name: 'desk'),
      ]);
      expect(saved.map((address) => (address.server, address.fingerprint)), [('aio.home:8443', theServerFingerprint)]);
      expect(client.runner.connections, hasLength(1));
      client.runner.welcome();
      await draw(tester);
      expect(find.text(homeAppToCome), findsOneWidget);
    });

    testWidgets('Back from the fingerprint returns to the form as typed, having sent nothing', (tester) async {
      final client = await startUnlockClient(tester, address: null);
      await typeServerAndCode(tester, server: 'aio.home', code: 'ABCDE23456');
      await tester.tap(find.text('Back'));
      await draw(tester);
      expect(find.text('aio.home'), findsOneWidget);
      expect(client.pairing.pairings, isEmpty);
    });

    testWidgets('a wrong or used code goes back to the form, marked on the code', (tester) async {
      final client = await startUnlockClient(tester, address: null);
      client.pairing.pairFailure = const ServiceRefused(403, 'wrong code');
      await typeServerAndCode(tester, server: 'aio.home', code: 'ABCDE23456');
      await tester.tap(find.text('They match, pair'));
      await draw(tester);
      expect(find.text('That code is not right.'), findsOneWidget);

      client.pairing.pairFailure = const ServiceRefused(410, 'gone');
      await tester.tap(find.text('Continue'));
      await draw(tester);
      await tester.tap(find.text('They match, pair'));
      await draw(tester);
      expect(find.text('That code ran out or was used. Make a new one.'), findsOneWidget);
    });

    testWidgets('a device already in the list goes on as paired', (tester) async {
      final saved = <RunnerAddress>[];
      final client = await startUnlockClient(tester, address: null, saved: saved);
      client.pairing.pairFailure = const ServiceRefused(409, 'already paired');
      await typeServerAndCode(tester, server: 'aio.home', code: 'ABCDE23456');
      await tester.tap(find.text('They match, pair'));
      await draw(tester);
      expect(saved, hasLength(1));
    });

    testWidgets('no code open on the server says so', (tester) async {
      final client = await startUnlockClient(tester, address: null);
      client.pairing.reachFailure = const ServiceUnreachable();
      await typeServerAndCode(tester, server: 'aio.home', code: 'ABCDE23456');
      expect(find.text('No pairing code is open there'), findsOneWidget);
      expect(field('Server'), findsOneWidget);
    });

    testWidgets('a secure store that refuses the address says so and stays on the comparison', (tester) async {
      await startUnlockClient(
        tester,
        address: null,
        onSaveAddress: (_) async => throw PlatformException(code: 'locked'),
      );
      await typeServerAndCode(tester, server: 'aio.home', code: 'ABCDE23456');
      await tester.tap(find.text('They match, pair'));
      await draw(tester);
      expect(find.text('Could not keep the server'), findsOneWidget);
      expect(find.text('They match, pair'), findsOneWidget);
    });

    testWidgets('Change server while unreachable opens pairing with Cancel back', (tester) async {
      final client = await startUnlockClient(tester, isRunnerReachable: false);
      expect(find.text('AIO cannot be reached'), findsOneWidget);
      await tester.tap(find.text('Change server'));
      await draw(tester);
      expect(find.text('Pair this device with AIO'), findsOneWidget);
      await tester.tap(find.text('Cancel'));
      await draw(tester);
      expect(find.text('AIO cannot be reached'), findsOneWidget);
      client.link.stop();
    });
  });

  group('not paired', () {
    testWidgets('a refused certificate shows the first 8 characters of this device and Pair again', (tester) async {
      final client = await startUnlockClient(tester, isRunnerReachable: false);
      client.unlock.stateFailure = const DeviceNotPaired();
      await _checkAgain(tester, client);
      expect(find.text('Confirm this device on a paired device'), findsOneWidget);
      expect(find.text('ab12cd34'), findsOneWidget);
      await tester.tap(find.text('Pair again'));
      await draw(tester);
      expect(find.text('Pair this device with AIO'), findsOneWidget);
      expect(find.text('Cancel'), findsOneWidget);
      client.link.stop();
    });

    testWidgets('a removed device loses the screens it showed', (tester) async {
      final client = await startUnlockClient(tester);
      client.runner.welcome();
      await draw(tester);
      expect(find.text(homeAppToCome), findsOneWidget);
      client.runner.isReachable = false;
      client.unlock.stateFailure = const DeviceNotPaired();
      await client.runner.current.drop();
      await draw(tester);
      await draw(tester);
      expect(find.text(homeAppToCome), findsNothing);
      expect(find.text('Confirm this device on a paired device'), findsOneWidget);
      client.link.stop();
    });
  });

  group('locked', () {
    testWidgets("asks for the passphrase in the client's own prompt, with the failed attempts and the warning", (
      tester,
    ) async {
      final client = await startLocked(
        tester,
        UnlockState(
          state: UnlockPhase.locked,
          failedAttempts: [FailedAttempt(device: 'phone', at: _failedAt)],
          warning: 'Less than 10 GB free on the server.',
        ),
      );
      expect(find.text('AIO is locked'), findsOneWidget);
      expect(field('Passphrase'), findsOneWidget);
      expect(tester.widget<EditableText>(field('Passphrase')).obscureText, isTrue);
      expect(find.text('phone'), findsOneWidget);
      expect(find.text('Less than 10 GB free on the server.'), findsOneWidget);
      client.link.stop();
    });

    testWidgets('a wrong passphrase says when the next try is accepted, clears the field and asks the state again', (
      tester,
    ) async {
      final client = await startLocked(tester, const UnlockState(state: UnlockPhase.locked));
      client.unlock.unlockOutcomes.add(const WrongPassphrase(nextTryIn: Duration(seconds: 2)));
      final callsBefore = client.unlock.stateCalls;
      await tester.enterText(field('Passphrase'), 'not it');
      await tester.tap(find.text('Unlock'));
      await draw(tester);
      expect(client.unlock.passphrases, ['not it']);
      expect(find.text('Wrong passphrase'), findsOneWidget);
      expect(find.text('The next try is accepted in 2 seconds.'), findsOneWidget);
      expect(tester.widget<EditableText>(field('Passphrase')).controller.text, isEmpty);
      expect(client.unlock.stateCalls, callsBefore + 1);
      client.link.stop();
    });

    testWidgets('a try during the wait says how long', (tester) async {
      final client = await startLocked(tester, const UnlockState(state: UnlockPhase.locked));
      client.unlock.unlockOutcomes.add(const MustWait(nextTryIn: Duration(seconds: 90)));
      await tester.enterText(field('Passphrase'), 'again');
      await tester.tap(find.text('Unlock'));
      await draw(tester);
      expect(find.text('Wait before the next try'), findsOneWidget);
      expect(find.textContaining('Try again in 2 minutes.'), findsOneWidget);
      client.link.stop();
    });

    testWidgets('an empty passphrase is not sent', (tester) async {
      final client = await startLocked(tester, const UnlockState(state: UnlockPhase.locked));
      await tester.tap(find.text('Unlock'));
      await draw(tester);
      expect(find.text('Type the passphrase.'), findsOneWidget);
      expect(client.unlock.passphrases, isEmpty);
      client.link.stop();
    });

    testWidgets('unlocked tries the runner at once and shows "runner not ready" while it connects', (tester) async {
      final client = await startLocked(tester, const UnlockState(state: UnlockPhase.locked));
      client.unlock.unlockOutcomes.add(const Unlocked(warning: 'runner not ready'));
      client.runner.isReachable = true;
      await tester.enterText(field('Passphrase'), 'the passphrase');
      await tester.tap(find.text('Unlock'));
      await draw(tester);
      expect(client.runner.connections, hasLength(1));
      expect(find.text('AIO is unlocked but not ready yet'), findsOneWidget);
      client.runner.welcome();
      await draw(tester);
      expect(find.text(homeAppToCome), findsOneWidget);
      client.link.stop();
    });

    testWidgets('polls every 30 s, lists a new failure, and connects when another device unlocked', (tester) async {
      final client = await startLocked(tester, const UnlockState(state: UnlockPhase.locked));
      client.unlock.currentState = UnlockState(
        state: UnlockPhase.locked,
        failedAttempts: [FailedAttempt(device: 'laptop', at: _failedAt)],
      );
      await _checkAgain(tester, client);
      expect(find.text('laptop'), findsOneWidget);

      client.unlock.currentState = const UnlockState(state: UnlockPhase.unlocked);
      client.runner.isReachable = true;
      await _checkAgain(tester, client);
      expect(client.runner.connections, isNotEmpty);
      client.link.stop();
    });

    testWidgets('another device unlocking shows it and holds the prompt', (tester) async {
      final client = await startLocked(tester, const UnlockState(state: UnlockPhase.unlocking));
      expect(find.text('Another device is unlocking AIO'), findsOneWidget);
      expect(tester.widget<EditableText>(field('Passphrase')).readOnly, isTrue);
      client.link.stop();
    });

    testWidgets('a failure on the server shows its reason', (tester) async {
      final client = await startLocked(tester, const UnlockState(state: UnlockPhase.locked));
      client.unlock.unlockOutcomes.add(const UnlockFailed(reason: 'cryptsetup failed'));
      await tester.enterText(field('Passphrase'), 'the passphrase');
      await tester.tap(find.text('Unlock'));
      await draw(tester);
      expect(find.text('AIO could not be unlocked'), findsOneWidget);
      expect(find.text('cryptsetup failed'), findsOneWidget);
      client.link.stop();
    });
  });

  group('devices', () {
    final added = DateTime.utc(2026, 12, 20, 12);

    Future<Client> openDevices(WidgetTester tester) async {
      final client = await startUnlockClient(tester);
      client.unlock.pairedDevices = [
        PairedDevice(name: 'desk', fingerprint: 'ab12cd34ef', state: DeviceState.active, added: added),
        PairedDevice(name: 'laptop', fingerprint: '99887766aa', state: DeviceState.active, added: added),
      ];
      client.runner.welcome();
      await draw(tester);
      await tester.tap(find.text('Devices'));
      await draw(tester);
      return client;
    }

    testWidgets('the sidebar opens Devices, listing each paired device with this one marked', (tester) async {
      await openDevices(tester);
      expect(find.text('Paired devices'), findsOneWidget);
      expect(find.textContaining('ab12cd34 · this device'), findsOneWidget);
      expect(find.text('laptop'), findsOneWidget);
    });

    testWidgets('Remove asks first, then removes the device and reloads the list', (tester) async {
      final client = await openDevices(tester);
      await tester.tap(find.text('Remove').last);
      await draw(tester);
      expect(find.text('Remove laptop?'), findsOneWidget);
      await tester.tap(find.text('Cancel'));
      await draw(tester);
      expect(client.unlock.removed, isEmpty);

      await tester.tap(find.text('Remove').last);
      await draw(tester);
      await tester.tap(find.text('Remove').last);
      await draw(tester);
      expect(client.unlock.removed, ['99887766aa']);
      expect(find.text('laptop'), findsNothing);
    });

    testWidgets('Add device shows the code as QR and text, waits, then confirms the new device', (tester) async {
      final client = await openDevices(tester);
      await tester.tap(find.text('Add device'));
      await draw(tester);
      expect(client.unlock.pairCodesMade, 1);
      expect(find.bySemanticsLabel('QR code with the server, the code and the server fingerprint'), findsOneWidget);
      expect(find.text('ABCDE23456'), findsOneWidget);
      expect(find.text('aio.dev.internal:8443'), findsOneWidget);
      expect(find.text(groupedFingerprint(theServerFingerprint)), findsOneWidget);
      expect(find.text('Waiting for the new device'), findsOneWidget);

      client.unlock.pairCodeAnswers.last.complete(const PairCodeOpen());
      await tester.pump(const Duration(seconds: 1));
      await draw(tester);
      expect(client.unlock.pairCodeAnswers, hasLength(2));

      client.unlock.pairCodeAnswers.last.complete(const PairCodePaired(name: 'phone', fingerprint: phoneFingerprint));
      await draw(tester);
      expect(find.text('Add phone?'), findsOneWidget);
      expect(find.text('f00dfeed'), findsOneWidget);
      await tester.tap(find.text('Add'));
      await draw(tester);
      expect(client.unlock.confirmed, [phoneFingerprint]);
      expect(find.text('Paired devices'), findsOneWidget);
    });

    testWidgets("Don't add drops the new device's waiting fingerprint", (tester) async {
      final client = await openDevices(tester);
      await tester.tap(find.text('Add device'));
      await draw(tester);
      client.unlock.pairCodeAnswers.last.complete(const PairCodePaired(name: 'phone', fingerprint: phoneFingerprint));
      await draw(tester);
      await tester.tap(find.text("Don't add"));
      await draw(tester);
      expect(client.unlock.confirmed, isEmpty);
      expect(client.unlock.removed, [phoneFingerprint]);
    });

    testWidgets('a code that runs out says so and New code makes another', (tester) async {
      final client = await openDevices(tester);
      await tester.tap(find.text('Add device'));
      await draw(tester);
      client.unlock.pairCodeAnswers.last.complete(const PairCodeExpired());
      await draw(tester);
      expect(find.text('The pairing code ran out'), findsOneWidget);
      await tester.tap(find.text('New code'));
      await draw(tester);
      expect(client.unlock.pairCodesMade, 2);
      expect(find.text('Waiting for the new device'), findsOneWidget);
    });

    testWidgets('a list that does not load says so with Try again', (tester) async {
      final client = await startUnlockClient(tester);
      client.unlock.deviceFailure = const ServiceUnreachable();
      client.runner.welcome();
      await draw(tester);
      await tester.tap(find.text('Devices'));
      await draw(tester);
      expect(find.text('Could not load the devices'), findsOneWidget);
      client.unlock.deviceFailure = null;
      await tester.tap(find.text('Try again'));
      await draw(tester);
      expect(find.text('Paired devices'), findsOneWidget);
    });
  });
}
