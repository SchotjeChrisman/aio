import 'package:aio_client/outbox/outbox_item.dart';
import 'package:aio_client/outbox/outbox_store.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'client_screens_test.dart' show draw, openAppThread;
import 'support/mail_screens.dart';
import 'support/send_client.dart';

final _now = DateTime.utc(2026, 12, 21, 12);

/// Sending at the approved screens' 1440 x 900, in both themes: the compose screen, a reply
/// on its way, and the outbox's states.
void main() {
  for (final brightness in Brightness.values) {
    final theme = brightness.name;

    Future<void> inTheme(WidgetTester tester) async {
      tester.platformDispatcher.platformBrightnessTestValue = brightness;
      addTearDown(tester.platformDispatcher.clearPlatformBrightnessTestValue);
    }

    Future<void> expectGolden(String name) =>
        expectLater(find.byType(WidgetsApp), matchesGoldenFile('goldens/${name}_$theme.png'));

    testWidgets('a new mail with a recipient chosen and another being typed, $theme', (tester) async {
      await inTheme(tester);
      final (:runner, link: _, session: _) = await startSendClient(tester, now: () => _now);
      await tester.tap(find.text('Mail'));
      await draw(tester);
      runner.screen(appInboxDocument());
      await draw(tester);
      await tester.tap(find.text('New mail'));
      await draw(tester);
      runner.screen(appComposeDocument());
      await draw(tester);
      final fields = find.byType(EditableText);
      await tester.enterText(fields.at(0), 'mara');
      await draw(tester);
      // The address shows in the suggestion only; the name is in the inbox too.
      await tester.tap(find.text('mara@lind.example'));
      await draw(tester);
      await tester.enterText(fields.at(3), 'Tickets for Friday');
      await tester.enterText(fields.at(4), 'I got two tickets for the concert after dinner.');
      await tester.enterText(fields.at(1), 'to');
      await draw(tester);
      await expectGolden('compose_new_mail');
    });

    testWidgets('a reply on its way, $theme', (tester) async {
      await inTheme(tester);
      final (:runner, link: _, session: _) = await startSendClient(tester, now: () => _now);
      await openAppThread(tester, runner);
      await typeReply(tester, 'See you at 20:00.');
      await tester.tap(find.text('Send'));
      await draw(tester);
      await expectGolden('reply_sending');
    });

    testWidgets('a reply waiting while AIO is out of reach, $theme', (tester) async {
      await inTheme(tester);
      final (:runner, :link, session: _) = await startSendClient(tester, now: () => _now);
      await openAppThread(tester, runner);
      await loseTheRunner(tester, runner);
      await typeReply(tester, 'See you at 20:00.');
      await tester.tap(find.text('Send'));
      await draw(tester);
      await expectGolden('outbox_waiting');
      // Its retry timer would outlive the test.
      link.stop();
    });

    testWidgets('a reply the runner was unsure of, $theme', (tester) async {
      await inTheme(tester);
      final (:runner, link: _, session: _) = await startSendClient(tester, now: () => _now);
      await openAppThread(tester, runner);
      await typeReply(tester, 'See you at 20:00.');
      await tester.tap(find.text('Send'));
      await draw(tester);
      runner.result('action-1', 'unknown');
      await draw(tester);
      await expectGolden('outbox_unsure');
    });

    testWidgets('the question before old items go, $theme', (tester) async {
      await inTheme(tester);
      final store = MemoryOutboxStore();
      for (final (id, hours) in [('kept-1', 30), ('kept-2', 27)]) {
        await store.save(
          OutboxItem(
            id: id,
            screen: 'mail/thread/1',
            action: 'mail.send',
            params: const {},
            madeAt: _now.subtract(Duration(hours: hours)),
          ),
        );
      }
      await startSendClient(tester, store: store, now: () => _now);
      await expectGolden('outbox_stale_question');
    });
  }
}
