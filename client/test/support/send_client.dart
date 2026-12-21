import 'package:aio_client/link/runner_link.dart';
import 'package:aio_client/outbox/outbox_store.dart';
import 'package:aio_client/session/client_session.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../client_screens_test.dart' show clientApp, draw;
import 'fake_runner.dart';

/// The client on a desktop-sized window over a fake runner, with an outbox [store] (empty
/// by default) and a clock, welcomed and listing Mail. Action ids are action-1, action-2 ...
Future<({FakeRunner runner, RunnerLink link, ClientSession session})> startSendClient(
  WidgetTester tester, {
  OutboxStore? store,
  DateTime Function()? now,
}) async {
  tester.view.physicalSize = const Size(1440, 900);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  final runner = FakeRunner();
  final link = RunnerLink(connect: runner.connect);
  var actions = 0;
  final session = ClientSession(link: link, newActionId: () => 'action-${++actions}', outboxStore: store, now: now);
  addTearDown(link.stop);
  await session.loadOutbox();
  link.start();
  await tester.pumpWidget(clientApp(session));
  await draw(tester);
  runner.welcome();
  runner.apps([mailApp]);
  await draw(tester);
  return (runner: runner, link: link, session: session);
}

/// Types [text] into the reply composer of the open thread.
Future<void> typeReply(WidgetTester tester, String text) async {
  await tester.enterText(find.byType(EditableText).last, text);
  await draw(tester);
}

/// The link goes down and stays down until the test lets it back.
Future<void> loseTheRunner(WidgetTester tester, FakeRunner runner) async {
  runner.isReachable = false;
  await runner.current.drop();
  await draw(tester);
}

/// The runner is reachable again and welcomes the client.
Future<void> regainTheRunner(WidgetTester tester, FakeRunner runner, RunnerLink link) async {
  runner.isReachable = true;
  link.retryNow();
  await draw(tester);
  runner.welcome();
  await draw(tester);
}
