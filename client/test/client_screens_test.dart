import 'package:aio_client/components/actions/ask_button.dart';
import 'package:aio_client/components/content/mail_row.dart';
import 'package:aio_client/components/shell/header.dart';
import 'package:aio_client/design/tokens.g.dart';
import 'package:aio_client/protocol/catalog.g.dart';
import 'package:aio_client/components/feedback/toast.dart';
import 'package:aio_client/components/inputs/text_field.dart';
import 'package:aio_client/link/runner_connection.dart';
import 'package:aio_client/link/runner_link.dart';
import 'package:aio_client/session/client_session.dart';
import 'package:aio_client/shell/client_app.dart';
import 'package:aio_client/shell/desktop_shell.dart';
import 'package:aio_client/shell/home_screen.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support/fake_runner.dart';
import 'support/mail_screens.dart';

const _device = DeviceFacts(fingerprint: 'ab12cd', name: 'desk');
const _serverFingerprint = '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef';
const _address = RunnerAddress(server: 'aio.dev.internal:8443', fingerprint: _serverFingerprint);

/// The client app with a runner address already kept, unless a test says otherwise.
ClientApp clientApp(
  ClientSession session, {
  bool isFirstRun = false,
  RunnerAddress? address = _address,
  Future<void> Function(RunnerAddress address)? onSaveAddress,
}) => ClientApp(
  session: session,
  device: _device,
  isFirstRun: isFirstRun,
  address: address,
  onSaveAddress: onSaveAddress ?? (_) async {},
);

/// A runner message reaches the session a microtask after the first pump has drawn its
/// frame, so drawing what it changed takes a second.
Future<void> draw(WidgetTester tester) async {
  await tester.pump();
  await tester.pump();
}

/// The client on a desktop-sized window over a fake runner, welcomed and listing Mail.
Future<({FakeRunner runner, RunnerLink link, ClientSession session})> startClient(WidgetTester tester) async {
  tester.view.physicalSize = const Size(1440, 900);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  final (:runner, :link, :session) = fakeSession();
  addTearDown(link.stop);
  link.start();
  await tester.pumpWidget(clientApp(session));
  await draw(tester);
  runner.welcome();
  runner.apps([mailApp]);
  await draw(tester);
  return (runner: runner, link: link, session: session);
}

/// Opens Mail from the sidebar and delivers its inbox.
Future<void> openInbox(WidgetTester tester, FakeRunner runner) async {
  await tester.tap(find.text('Mail'));
  await draw(tester);
  runner.screen(inboxDocument());
  await draw(tester);
}

/// Opens the first thread from the inbox and delivers it.
Future<void> openThread(WidgetTester tester, FakeRunner runner, {Map<String, dynamic>? document}) async {
  await openInbox(tester, runner);
  await tester.tap(find.text('Mara Lind'));
  await draw(tester);
  runner.screen(document ?? threadDocument());
  await draw(tester);
}

/// Opens Mail and its first thread with the documents shaped as the Mail app sends them.
Future<void> openAppThread(WidgetTester tester, FakeRunner runner) async {
  await tester.tap(find.text('Mail'));
  await draw(tester);
  runner.screen(appInboxDocument());
  await draw(tester);
  await tester.tap(find.text('Mara Lind'));
  await draw(tester);
  runner.screen(appThreadDocument());
  await draw(tester);
}

void main() {
  group('desktop shell', () {
    testWidgets('lists Home and each app in the sidebar, Home open first', (tester) async {
      await startClient(tester);
      expect(find.text('Home'), findsWidgets);
      expect(find.text('Mail'), findsOneWidget);
      expect(find.text(homeAppToCome), findsOneWidget);
    });

    testWidgets("opening an app opens its start screen with the runner and draws it", (tester) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      await openInbox(tester, runner);
      expect(runner.sentOfType('open').single['screen'], 'mail/inbox');
      expect(find.byType(AioMailRow), findsNWidgets(2));
      expect(find.text('Dinner on Friday?'), findsOneWidget);
      expect(find.text('Inbox'), findsOneWidget);
    });

    testWidgets('shows connecting, then unreachable with Try again', (tester) async {
      final (:runner, :link, :session) = fakeSession();
      addTearDown(link.stop);
      runner.isReachable = false;
      await tester.pumpWidget(clientApp(session));
      expect(find.text('Connecting to AIO'), findsOneWidget);
      link.start();
      await draw(tester);
      expect(find.text('AIO cannot be reached'), findsOneWidget);
      runner.isReachable = true;
      await tester.tap(find.text('Try again'));
      await draw(tester);
      expect(runner.connections, hasLength(1));
      expect(find.text('Connecting to AIO'), findsOneWidget);
    });

    testWidgets('a runner on another protocol major gets the Update screen', (tester) async {
      final (:runner, :link, :session) = fakeSession();
      addTearDown(link.stop);
      await tester.pumpWidget(clientApp(session));
      link.start();
      await draw(tester);
      runner.welcome(refused: true);
      await draw(tester);
      expect(find.text('Update AIO'), findsOneWidget);
    });

    testWidgets('after a drop the screen stays, marked as not connected', (tester) async {
      final (:runner, :link, session: _) = await startClient(tester);
      await openInbox(tester, runner);
      runner.isReachable = false;
      await runner.current.drop();
      await draw(tester);
      expect(find.text('Not connected'), findsOneWidget);
      expect(find.text('Dinner on Friday?'), findsOneWidget);
      link.stop();
    });
  });

  group('desktop panes', () {
    AioMailRow row(WidgetTester tester, String sender) =>
        tester.widget<AioMailRow>(find.ancestor(of: find.text(sender), matching: find.byType(AioMailRow)));

    testWidgets('an open app shows its start screen as the list pane, nothing selected yet', (tester) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      await openInbox(tester, runner);
      expect(find.byType(AioMailRow), findsNWidgets(2));
      expect(find.text('Nothing selected'), findsOneWidget);
      expect(row(tester, 'Mara Lind').props.selected, isNot(true));
    });

    testWidgets('a row opens its screen beside the list, and that row is drawn selected', (tester) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      await openThread(tester, runner);
      expect(find.byType(AioMailRow), findsNWidgets(2), reason: 'the list stays beside the thread');
      expect(find.text('Mark as read'), findsOneWidget);
      expect(row(tester, 'Mara Lind').props.selected, isTrue);
      expect(row(tester, 'City Library').props.selected, isNot(true));
    });

    testWidgets('another row replaces the reading pane instead of stacking on it', (tester) async {
      final (:runner, link: _, :session) = await startClient(tester);
      await openThread(tester, runner);
      await tester.tap(find.text('City Library'));
      await draw(tester);
      expect(session.navigation.openStack, ['mail/inbox', 'mail/thread/t2']);
      expect(runner.sentOfType('close').single['screen'], 'mail/thread/t1');
      expect(row(tester, 'City Library').props.selected, isTrue);
      expect(row(tester, 'Mara Lind').props.selected, isNot(true));
    });

    testWidgets("one header in the desktop place shows the reading pane's trail; the panes draw none", (
      tester,
    ) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      await openAppThread(tester, runner);
      final header = tester.widget<AioHeader>(find.byType(AioHeader));
      expect(header.props.place, HeaderPlace.DESKTOP);
      expect([...?header.props.trail, header.props.title], ['Mail', 'Inbox', 'Dinner on Friday?']);
      expect(find.byType(AioAskButton), findsNothing);
    });

    testWidgets("with nothing selected the header is the start screen's", (tester) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      await tester.tap(find.text('Mail'));
      await draw(tester);
      runner.screen(appInboxDocument());
      await draw(tester);
      final header = tester.widget<AioHeader>(find.byType(AioHeader));
      expect([header.props.place, header.props.title, header.props.note], [HeaderPlace.DESKTOP, 'Inbox', '3 unread']);
    });

    testWidgets('a narrow window shows one screen at a time with the header the app sent', (tester) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      tester.view.physicalSize = const Size(twoPaneMinWidth - 1, 900);
      await openAppThread(tester, runner);
      expect(find.byType(AioMailRow), findsNothing);
      expect(tester.widget<AioHeader>(find.byType(AioHeader)).props.place, HeaderPlace.DEEP);
      expect(find.byType(AioAskButton), findsOneWidget);
    });
  });

  group('screens', () {
    testWidgets("Text draws its three sizes from the design's type tokens", (tester) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      Map<String, dynamic> text(String words, String? size) => {
        'id': words,
        'element': {
          'type': 'Text',
          'props': {'text': words, 'size': ?size},
        },
      };
      await openThread(
        tester,
        runner,
        document: threadDocument(
          extra: [text('A title', 'Title'), text('Some body', 'Body'), text('A note', 'Note'), text('Unsized', null)],
        ),
      );
      TextStyle style(String words) => tester.widget<Text>(find.text(words)).style!;
      for (final (words, expected) in [
        ('A title', AioType.s16Bold),
        ('Some body', AioType.s14Regular),
        ('A note', AioType.s12Regular),
        ('Unsized', AioType.s14Regular),
      ]) {
        expect((style(words).fontSize, style(words).fontWeight), (expected.fontSize, expected.fontWeight), reason: words);
      }
    });

    testWidgets("a title Text takes the row's free space, so the rest sits at the end", (tester) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      await openAppThread(tester, runner);
      final head = find.ancestor(of: find.text('4 mails'), matching: find.byType(Row)).first;
      final title = find.descendant(of: head, matching: find.text('Dinner on Friday?'));
      expect(tester.getTopLeft(title).dx, tester.getTopLeft(head).dx);
      expect(tester.getSize(title).width, greaterThan(400), reason: 'the title fills what the count and tools leave');
      expect(tester.getTopRight(find.bySemanticsLabel('Mark as unread')).dx, tester.getTopRight(head).dx);
      expect(tester.getSize(head).width, 544, reason: "the design's thread column, not the whole pane");
    });

    testWidgets('a patch from the held version updates the screen', (tester) async {
      final (:runner, link: _, :session) = await startClient(tester);
      await openInbox(tester, runner);
      runner.patch(
        'mail/inbox',
        from: 1,
        to: 2,
        operations: [
          {'op': 'replace', 'path': '/state/threads/0/subject', 'value': 'Lunch instead?'},
        ],
      );
      await draw(tester);
      expect(find.text('Lunch instead?'), findsOneWidget);
      expect(session.screen('mail/inbox')!.version, 2);
    });

    testWidgets('a patch from another version is not applied; the screen is asked for again', (tester) async {
      final (:runner, link: _, :session) = await startClient(tester);
      await openInbox(tester, runner);
      runner.patch(
        'mail/inbox',
        from: 4,
        to: 5,
        operations: [
          {'op': 'replace', 'path': '/state/threads/0/subject', 'value': 'Lunch instead?'},
        ],
      );
      await draw(tester);
      expect(find.text('Dinner on Friday?'), findsOneWidget);
      expect(runner.sent.skip(runner.sent.length - 2).toList(), [
        {'type': 'close', 'screen': 'mail/inbox'},
        {'type': 'open', 'screen': 'mail/inbox'},
      ]);
      runner.screen(inboxDocument(version: 5, firstSubject: 'Lunch instead?'));
      await draw(tester);
      expect(find.text('Lunch instead?'), findsOneWidget);
      expect(session.screen('mail/inbox')!.version, 5);
    });

    testWidgets('an element type the client lacks draws "Update AIO to see this"', (tester) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      await openThread(
        tester,
        runner,
        document: threadDocument(
          extra: [
            {
              'id': 'hologram',
              'element': {'type': 'Hologram', 'props': {}},
            },
          ],
        ),
      );
      expect(find.text('Update AIO to see this'), findsOneWidget);
      expect(find.text('Mark as read'), findsOneWidget);
    });

    testWidgets('an element whose props do not match the catalog is drawn as a notice alone', (tester) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      await openThread(
        tester,
        runner,
        document: threadDocument(
          extra: [
            {
              'id': 'broken',
              'element': {
                'type': 'Button',
                'props': {'kind': 'Sparkly', 'label': 'x'},
              },
            },
          ],
        ),
      );
      expect(find.text('This part could not be shown'), findsOneWidget);
      expect(find.text('Mark as read'), findsOneWidget);
    });

    testWidgets("the Screen's open event fires once, after it is first drawn", (tester) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      await openThread(tester, runner);
      runner.patch(
        'mail/thread/t1',
        from: 1,
        to: 2,
        operations: [
          {'op': 'replace', 'path': '/state/thread/subject', 'value': 'Dinner?'},
        ],
      );
      await draw(tester);
      await draw(tester);
      final opened = runner.sentOfType('action').where((action) => action['action'] == 'mail.opened').toList();
      expect(opened, hasLength(1));
      expect(opened.single['params'], {'thread': 't1'});
    });

    testWidgets('typing writes into the state and actions read it from there', (tester) async {
      final (:runner, link: _, :session) = await startClient(tester);
      await openThread(tester, runner);
      await tester.enterText(find.byType(EditableText), 'Yes, 19:30');
      await draw(tester);
      expect(session.screen('mail/thread/t1')!.state, containsPair('draft', {'text': 'Yes, 19:30'}));
      await tester.tap(find.text('Send'));
      await draw(tester);
      final reply = runner.sentOfType('action').singleWhere((action) => action['action'] == 'mail.reply');
      expect(reply['params'], {'text': 'Yes, 19:30'});
    });
  });

  group('navigation', () {
    testWidgets('navigate pushes the thread; the Header trail goes back and closes it', (tester) async {
      final (:runner, link: _, :session) = await startClient(tester);
      await openThread(tester, runner);
      expect(runner.sentOfType('open').map((open) => open['screen']), ['mail/inbox', 'mail/thread/t1']);
      expect(find.text('Mark as read'), findsOneWidget);
      expect(session.navigation.openStack, ['mail/inbox', 'mail/thread/t1']);

      await tester.tap(find.text('Inbox'));
      await draw(tester);
      expect(session.navigation.openStack, ['mail/inbox']);
      expect(runner.sentOfType('close').single['screen'], 'mail/thread/t1');
      expect(find.byType(AioMailRow), findsNWidgets(2), reason: 'the inbox was kept open, so it shows at once');
    });

    testWidgets('the built-in back pops one screen', (tester) async {
      final (:runner, link: _, :session) = await startClient(tester);
      await openThread(tester, runner);
      await tester.tap(find.text('Back to inbox'));
      await draw(tester);
      expect(session.navigation.openStack, ['mail/inbox']);
      expect(runner.sentOfType('action').where((action) => action['action'] == 'back'), isEmpty);
    });

    testWidgets('Home and back to the app keeps where the user was', (tester) async {
      final (:runner, link: _, :session) = await startClient(tester);
      await openThread(tester, runner);
      await tester.tap(find.text('Home').first);
      await draw(tester);
      expect(find.text(homeAppToCome), findsOneWidget);
      await tester.tap(find.text('Mail'));
      await draw(tester);
      expect(find.text('Mark as read'), findsOneWidget);
      expect(runner.sentOfType('close'), isEmpty);
    });
  });

  group('actions', () {
    testWidgets('the optimistic change shows at once and stays when the runner confirms it', (tester) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      await openThread(tester, runner);
      await tester.tap(find.text('Mark as read'));
      await draw(tester);
      final action = runner.sentOfType('action').last;
      expect(action, {
        'type': 'action',
        'action': 'mail.mark_read',
        'id': 'action-2',
        'params': {'thread': 't1'},
        'screen': 'mail/thread/t1',
      });
      expect(find.text('Mark as unread'), findsOneWidget);
      expect(find.text('Mark as read'), findsNothing);

      // The runner's order: the app's new screen first, then the result.
      runner.patch(
        'mail/thread/t1',
        from: 1,
        to: 2,
        operations: [
          for (final operation in markReadOperations) {...operation, 'path': '/state${operation['path']}'},
        ],
      );
      runner.result('action-2', 'done');
      await draw(tester);
      expect(find.text('Mark as unread'), findsOneWidget);
      expect(find.byType(AioToast), findsNothing);
    });

    testWidgets('a refused action rolls back and shows the reason in a Toast for a while', (tester) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      await openThread(tester, runner);
      await tester.tap(find.text('Mark as read'));
      await draw(tester);
      expect(find.text('Mark as unread'), findsOneWidget);

      runner.result('action-2', 'refused', reason: 'The mail server said no.');
      await draw(tester);
      expect(find.text('Mark as read'), findsOneWidget);
      expect(find.text('The mail server said no.'), findsOneWidget);
      await tester.pump(toastLife + const Duration(milliseconds: 100));
      expect(find.byType(AioToast), findsNothing);
    });

    testWidgets('a failed action rolls back too', (tester) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      await openThread(tester, runner);
      await tester.tap(find.text('Mark as read'));
      await draw(tester);
      runner.result('action-2', 'failed', reason: 'Timed out.');
      await draw(tester);
      expect(find.text('Mark as read'), findsOneWidget);
      expect(find.text('Timed out.'), findsOneWidget);
      await tester.pump(toastLife);
    });

    testWidgets('an action while not connected changes nothing and says so', (tester) async {
      final (:runner, :link, session: _) = await startClient(tester);
      await openThread(tester, runner);
      runner.isReachable = false;
      await runner.current.drop();
      await draw(tester);
      await tester.tap(find.text('Mark as read'));
      await draw(tester);
      expect(find.text('Mark as read'), findsOneWidget);
      expect(find.text(notConnectedReason), findsOneWidget);
      await tester.pump(toastLife);
      link.stop();
    });

    testWidgets('after a reconnect the screens are opened again and unanswered actions resent under their ids', (
      tester,
    ) async {
      final (:runner, link: _, session: _) = await startClient(tester);
      await openThread(tester, runner);
      await tester.tap(find.text('Mark as read'));
      await draw(tester);
      await runner.current.drop();
      await draw(tester);
      expect(find.text('Mark as unread'), findsOneWidget, reason: 'the change is still waiting for its result');

      runner.welcome();
      await draw(tester);
      final resent = runner.current.sent;
      expect(resent.where((message) => message['type'] == 'open').map((open) => open['screen']).toSet(), {
        'mail/inbox',
        'mail/thread/t1',
      });
      // action-1 is the thread's open event, also still unanswered.
      expect(resent.where((message) => message['type'] == 'action').map((action) => action['id']), [
        'action-1',
        'action-2',
      ]);
      runner.result('action-2', 'done');
      await draw(tester);
    });
  });

  group('first start', () {
    /// The editable text of the field labelled [label].
    Finder field(String label) =>
        find.descendant(of: find.widgetWithText(AioTextField, label), matching: find.byType(EditableText));

    /// The client on first start with nothing kept; what Connect saves goes into the list
    /// and reconnects the link, as main.dart does.
    Future<({FakeRunner runner, List<RunnerAddress> saved})> startFresh(WidgetTester tester) async {
      final (:runner, :link, :session) = fakeSession();
      addTearDown(link.stop);
      final saved = <RunnerAddress>[];
      await tester.pumpWidget(
        clientApp(
          session,
          isFirstRun: true,
          address: null,
          onSaveAddress: (address) async {
            saved.add(address);
            link.reconnect();
          },
        ),
      );
      return (runner: runner, saved: saved);
    }

    Future<void> typeAddress(WidgetTester tester, {required String server, required String fingerprint}) async {
      await tester.enterText(field('Server'), server);
      await tester.enterText(field('Server fingerprint'), fingerprint);
      await tester.tap(find.text('Connect'));
      await draw(tester);
    }

    testWidgets('with no address kept asks for one, with no way back, and does not connect', (tester) async {
      final (:runner, saved: _) = await startFresh(tester);
      expect(find.text('Connect to AIO'), findsOneWidget);
      expect(field('Server'), findsOneWidget);
      expect(field('Server fingerprint'), findsOneWidget);
      expect(find.text('Cancel'), findsNothing);
      expect(runner.connections, isEmpty);
    });

    testWidgets('a bad address or fingerprint is marked on its field and nothing is kept', (tester) async {
      final (:runner, :saved) = await startFresh(tester);
      await typeAddress(tester, server: 'aio.dev.internal', fingerprint: 'ab12');
      expect(find.text('Type a host and port, like aio.dev.internal:8443.'), findsOneWidget);
      expect(find.text('A fingerprint is 64 hex characters.'), findsOneWidget);
      expect(saved, isEmpty);
      expect(runner.connections, isEmpty);
    });

    testWidgets('keeps the fingerprint as lower-case hex, connects, and shows this device until let in', (
      tester,
    ) async {
      final (:runner, :saved) = await startFresh(tester);
      final typedFingerprint = _serverFingerprint.toUpperCase().replaceAllMapped(RegExp('..'), (pair) => '${pair[0]}:');
      await typeAddress(tester, server: ' aio.dev.internal:8443 ', fingerprint: typedFingerprint);
      expect(saved.map((address) => (address.server, address.fingerprint)), [
        ('aio.dev.internal:8443', _serverFingerprint),
      ]);
      expect(runner.connections, hasLength(1));
      expect(find.text('ab12cd'), findsOneWidget);
      expect(find.text('dev/add-device.sh desk ab12cd'), findsOneWidget);
      expect(find.text('Waiting for AIO at aio.dev.internal:8443 to let this device in'), findsOneWidget);

      runner.welcome();
      await draw(tester);
      expect(find.text(homeAppToCome), findsOneWidget);
    });

    testWidgets('Copy copies the fingerprint and Copy command the command', (tester) async {
      final copied = <String>[];
      tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(SystemChannels.platform, (call) async {
        if (call.method == 'Clipboard.setData') copied.add((call.arguments as Map)['text'] as String);
        return null;
      });
      addTearDown(() => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(SystemChannels.platform, null));
      final (:runner, :link, :session) = fakeSession();
      addTearDown(link.stop);
      await tester.pumpWidget(clientApp(session, isFirstRun: true));
      await tester.tap(find.text('Copy'));
      await tester.tap(find.text('Copy command'));
      await draw(tester);
      expect(copied, ['ab12cd', 'dev/add-device.sh desk ab12cd']);
    });

    testWidgets('Change server goes back to the settings filled in; Cancel returns', (tester) async {
      final (:runner, :link, :session) = fakeSession();
      addTearDown(link.stop);
      await tester.pumpWidget(clientApp(session, isFirstRun: true));
      await tester.tap(find.text('Change server'));
      await draw(tester);
      expect(find.text('aio.dev.internal:8443'), findsOneWidget);
      expect(find.text(_serverFingerprint), findsOneWidget);
      await tester.tap(find.text('Cancel'));
      await draw(tester);
      expect(find.text('Add this device to AIO'), findsOneWidget);
    });

    testWidgets('a new address while unreachable shows the setup screen until that runner lets it in', (tester) async {
      final (:runner, :link, :session) = fakeSession();
      addTearDown(link.stop);
      runner.isReachable = false;
      final saved = <RunnerAddress>[];
      await tester.pumpWidget(clientApp(session, onSaveAddress: (address) async => saved.add(address)));
      link.start();
      await draw(tester);
      await tester.tap(find.text('Change server'));
      await draw(tester);
      await tester.enterText(field('Server'), 'aio.home:9443');
      await tester.tap(find.text('Connect'));
      await draw(tester);
      expect(saved.single.server, 'aio.home:9443');
      expect(find.text('Waiting for AIO at aio.home:9443 to let this device in'), findsOneWidget);
      link.stop();
    });

    testWidgets('a secure store that refuses the settings says so and stays on the form', (tester) async {
      final (:runner, :link, :session) = fakeSession();
      addTearDown(link.stop);
      await tester.pumpWidget(
        clientApp(
          session,
          isFirstRun: true,
          address: null,
          onSaveAddress: (_) async => throw PlatformException(code: 'locked'),
        ),
      );
      await typeAddress(tester, server: 'aio:8443', fingerprint: _serverFingerprint);
      expect(find.text('Could not keep these settings'), findsOneWidget);
      expect(field('Server'), findsOneWidget);
    });
  });
}
