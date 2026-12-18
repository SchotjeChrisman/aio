import 'dart:async';
import 'dart:io';

import 'package:aio_client/link/runner_connection.dart';
import 'package:aio_client/link/runner_link.dart';
import 'package:aio_client/protocol/link.g.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support/fake_runner.dart';

void main() {
  testWidgets('says hello on connect and is connected once welcomed', (tester) async {
    final runner = FakeRunner();
    final link = RunnerLink(connect: runner.connect)..start();
    await tester.pump();
    expect(runner.sent.single, {'type': 'hello', 'catalog': 1, 'client_version': clientVersion, 'protocol': 1, 'saved': []});
    expect(link.phase.value, LinkPhase.connecting);
    expect(link.send('open', {'screen': 'mail/inbox'}), isFalse, reason: 'nothing goes out before the welcome');
    runner.welcome();
    await tester.pump();
    expect(link.phase.value, LinkPhase.connected);
    expect(link.send('open', {'screen': 'mail/inbox'}), isTrue);
    expect(runner.sent.last, {'type': 'open', 'screen': 'mail/inbox'});
    link.stop();
  });

  testWidgets('turns frames into the generated messages and drops ones it cannot read', (tester) async {
    final runner = FakeRunner();
    final link = RunnerLink(connect: runner.connect)..start();
    final received = <Object>[];
    link.messages.listen(received.add);
    await tester.pump();
    runner.welcome();
    runner.result('a', 'done');
    runner.current.deliver({'type': 'result', 'id': 'b', 'status': 'lost'});
    runner.current.deliver({'type': 'notify', 'title': 'x'});
    await tester.pump();
    expect(received.map((message) => message.runtimeType), [WelcomeMessage, ResultMessage]);
    link.stop();
  });

  testWidgets('reconnects at once after a drop, then backs off while unreachable', (tester) async {
    final runner = FakeRunner();
    final link = RunnerLink(connect: runner.connect)..start();
    await tester.pump();
    runner.welcome();
    await tester.pump();

    runner.isReachable = false;
    await runner.current.drop();
    await tester.pump();
    expect(link.phase.value, LinkPhase.unreachable);

    runner.isReachable = true;
    await tester.pump(const Duration(milliseconds: 900));
    expect(runner.connections, hasLength(1), reason: 'the first retry waits a second');
    await tester.pump(const Duration(milliseconds: 200));
    expect(runner.connections, hasLength(2));
    expect(runner.current.sent.single['type'], 'hello');
    runner.welcome();
    await tester.pump();
    expect(link.phase.value, LinkPhase.connected);
    link.stop();
  });

  testWidgets('doubles the wait after each failure, and Try again skips it', (tester) async {
    final runner = FakeRunner()..isReachable = false;
    final link = RunnerLink(connect: runner.connect)..start();
    await tester.pump();
    await tester.pump(const Duration(seconds: 1));
    await tester.pump(const Duration(seconds: 2));
    expect(link.phase.value, LinkPhase.unreachable);

    runner.isReachable = true;
    await tester.pump(const Duration(seconds: 3));
    expect(runner.connections, isEmpty, reason: 'the third wait is four seconds');
    link.retryNow();
    await tester.pump();
    expect(runner.connections, hasLength(1));
    link.stop();
  });

  testWidgets('stops for good when the runner refuses the protocol', (tester) async {
    final runner = FakeRunner();
    final link = RunnerLink(connect: runner.connect)..start();
    await tester.pump();
    runner.welcome(refused: true);
    await tester.pump(const Duration(minutes: 5));
    expect(link.phase.value, LinkPhase.refused);
    expect(runner.connections, hasLength(1));
    link.stop();
  });

  group('reconnect', () {
    /// A link whose every connect waits until the test completes it.
    ({RunnerLink link, List<Completer<RunnerConnection>> attempts}) linkWithHeldAttempts() {
      final attempts = <Completer<RunnerConnection>>[];
      final link = RunnerLink(
        connect: () {
          final attempt = Completer<RunnerConnection>();
          attempts.add(attempt);
          return attempt.future;
        },
      );
      return (link: link, attempts: attempts);
    }

    testWidgets('connects again at once, skipping the backoff', (tester) async {
      final runner = FakeRunner()..isReachable = false;
      final link = RunnerLink(connect: runner.connect)..start();
      await tester.pump();
      await tester.pump(const Duration(seconds: 1));
      expect(link.phase.value, LinkPhase.unreachable);

      runner.isReachable = true;
      link.reconnect();
      expect(link.phase.value, LinkPhase.connecting);
      await tester.pump();
      expect(runner.connections, hasLength(1));
      expect(runner.current.sent.single['type'], 'hello');
      link.stop();
    });

    testWidgets('a connection the replaced attempt opens late is closed, not used', (tester) async {
      final (:link, :attempts) = linkWithHeldAttempts();
      link.start();
      await tester.pump();
      link.reconnect();
      await tester.pump();
      expect(attempts, hasLength(2));

      final fresh = FakeConnection();
      attempts[1].complete(fresh);
      await tester.pump();
      final stale = FakeConnection();
      attempts[0].complete(stale);
      await tester.pump();
      expect(fresh.sent.single['type'], 'hello');
      expect(stale.sent, isEmpty);
      expect(stale.isClosed, isTrue);
      link.stop();
    });

    testWidgets('the replaced attempt failing late does not mark the link unreachable', (tester) async {
      final (:link, :attempts) = linkWithHeldAttempts();
      link.start();
      await tester.pump();
      link.reconnect();
      await tester.pump();
      attempts[0].completeError(const SocketException('old address'));
      await tester.pump(const Duration(minutes: 1));
      expect(link.phase.value, LinkPhase.connecting);
      expect(attempts, hasLength(2), reason: 'no retry was scheduled for the old attempt');
      link.stop();
    });
  });
}
