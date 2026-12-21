import 'package:aio_client/outbox/outbox_item.dart';
import 'package:aio_client/outbox/outbox_store.dart';
import 'package:aio_client/session/client_session.dart';
import 'package:flutter_test/flutter_test.dart';

import 'client_screens_test.dart' show draw, openAppThread;
import 'support/send_client.dart';

const _reply = 'See you at 20:00.';
final _now = DateTime.utc(2026, 12, 21, 12);

List<Map<String, dynamic>> _actions(Iterable<Map<String, dynamic>> sent) =>
    sent.where((message) => message['type'] == 'action').toList();

/// A reply waiting from an earlier run, made [age] ago.
Future<MemoryOutboxStore> _storeWithReply(Duration age) async {
  final store = MemoryOutboxStore();
  await store.save(
    OutboxItem(
      id: 'kept-1',
      screen: 'mail/thread/1',
      action: 'mail.send',
      params: {'text': 'From before'},
      madeAt: _now.subtract(age),
    ),
  );
  return store;
}

void main() {
  testWidgets('a reply made while AIO is out of reach waits in the outbox and goes when the link returns', (
    tester,
  ) async {
    final (:runner, :link, :session) = await startSendClient(tester, now: () => _now);
    await openAppThread(tester, runner);
    await loseTheRunner(tester, runner);

    await typeReply(tester, _reply);
    await tester.tap(find.text('Send'));
    await draw(tester);

    expect(find.text(_reply), findsNothing, reason: 'the text goes at once');
    expect(find.text('Sending…'), findsOneWidget);
    expect(find.text('Mail: waiting to send'), findsOneWidget);
    expect(find.text(notConnectedReason), findsNothing, reason: 'a queueable action is not refused offline');
    expect(_actions(runner.sent), isEmpty);

    await regainTheRunner(tester, runner, link);
    final sent = _actions(runner.current.sent).single;
    expect(sent['id'], 'action-1');
    expect(sent['action'], 'mail.send');
    expect(sent['params']['text'], _reply);
    expect(sent['params']['to'], [
      {'name': 'Mara Lind', 'address': 'mara@lind.example'},
    ]);
    expect(find.text('Mail: waiting to send'), findsNothing, reason: 'on its way, the screen shows it');

    runner.result('action-1', 'done');
    await draw(tester);
    expect(session.outbox.isEmpty, isTrue);
  });

  testWidgets('a refused send rolls back and says why', (tester) async {
    final (:runner, link: _, :session) = await startSendClient(tester, now: () => _now);
    await openAppThread(tester, runner);
    await typeReply(tester, _reply);
    await tester.tap(find.text('Send'));
    await draw(tester);
    expect(_actions(runner.sent).single['id'], 'action-1');

    runner.result('action-1', 'failed', reason: '550 no such user');
    await draw(tester);

    expect(find.text('550 no such user'), findsOneWidget);
    expect(find.text(_reply), findsOneWidget, reason: 'the text comes back');
    expect(find.text('Sending…'), findsNothing);
    expect(session.outbox.isEmpty, isTrue);
    await tester.pump(toastLife);
  });

  testWidgets('an unsure send offers Check, Send again under a new id, and Dismiss', (tester) async {
    final (:runner, link: _, :session) = await startSendClient(tester, now: () => _now);
    await openAppThread(tester, runner);
    await typeReply(tester, _reply);
    await tester.tap(find.text('Send'));
    await draw(tester);

    runner.result('action-1', 'unknown');
    await draw(tester);
    expect(find.text('Mail: unsure if sent'), findsOneWidget);

    await tester.tap(find.text('Check'));
    await draw(tester);
    expect(session.navigation.openStack.last, 'mail/thread/1');
    expect(find.text('Mail: unsure if sent'), findsOneWidget, reason: 'checking keeps it');

    await tester.tap(find.text('Send again'));
    await draw(tester);
    final again = _actions(runner.sent).last;
    expect(again['id'], 'action-2');
    expect(again['params']['text'], _reply);
    expect(find.text('Mail: unsure if sent'), findsNothing);

    runner.result('action-2', 'unknown');
    await draw(tester);
    await tester.tap(find.text('Dismiss'));
    await draw(tester);
    expect(session.outbox.isEmpty, isTrue);
    expect(find.text('Mail: unsure if sent'), findsNothing);
  });

  testWidgets('the outbox an earlier run kept goes when the link comes up, under its own id', (tester) async {
    final store = await _storeWithReply(const Duration(hours: 2));
    final (:runner, link: _, session: _) = await startSendClient(tester, store: store, now: () => _now);
    expect(_actions(runner.sent).single['id'], 'kept-1');
    runner.result('kept-1', 'done');
    await draw(tester);
    expect(await store.load(), isEmpty, reason: 'done leaves the store too');
  });

  testWidgets('items older than a day wait for the user\'s yes; Not now keeps them with Send now', (tester) async {
    final store = await _storeWithReply(const Duration(hours: 26));
    final (:runner, link: _, session: _) = await startSendClient(tester, store: store, now: () => _now);

    expect(_actions(runner.sent), isEmpty);
    expect(find.text('Send 1 waiting item from yesterday?'), findsOneWidget);

    await tester.tap(find.text('Not now'));
    await draw(tester);
    expect(find.text('Send 1 waiting item from yesterday?'), findsNothing);
    expect(find.text('Mail: waiting since yesterday'), findsOneWidget);
    expect(_actions(runner.sent), isEmpty);

    await tester.tap(find.text('Send now'));
    await draw(tester);
    expect(_actions(runner.sent).single['id'], 'kept-1');
  });

  testWidgets('saying Send to the question sends the old items', (tester) async {
    final store = await _storeWithReply(const Duration(days: 3));
    final (:runner, link: _, session: _) = await startSendClient(tester, store: store, now: () => _now);
    expect(find.text('Send 1 waiting item from 3 days ago?'), findsOneWidget);
    await tester.tap(find.text('Send').last);
    await draw(tester);
    expect(_actions(runner.sent).single['id'], 'kept-1');
    expect(find.text('Send 1 waiting item from 3 days ago?'), findsNothing);
  });
}
