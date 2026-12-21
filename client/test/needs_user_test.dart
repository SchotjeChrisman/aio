import 'package:aio_client/protocol/link.g.dart';
import 'package:aio_client/session/client_session.dart';
import 'package:aio_client/session/needs_user_text.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support/fake_runner.dart';

NeedsUserMessage _needs(Object? step) => NeedsUserMessage(app: 'app-mail', account: 'me@example.org', step: step);

void main() {
  final apps = [AppEntry.fromJson(mailApp)];

  test('the notification names the app by its title and says what the step asks', () {
    expect(needsUserText(_needs({'kind': 'login', 'fields': []}), apps), 'Mail: sign in to me@example.org.');
    expect(needsUserText(_needs({'kind': 'code', 'label': 'Code'}), apps), 'Mail: type the code for me@example.org.');
    expect(needsUserText(_needs({'kind': 'qr', 'payload': 'x'}), apps), 'Mail: link me@example.org.');
    expect(needsUserText(_needs({'kind': 'passkey'}), apps), 'Mail needs you for me@example.org.');
    expect(needsUserText(_needs('not a step'), const []), 'app-mail needs you for me@example.org.');
  });

  testWidgets('a needs_user message shows as a Toast and the badge comes with the apps', (tester) async {
    final (:runner, :link, :session) = fakeSession();
    addTearDown(link.stop);
    link.start();
    await tester.pump();
    runner.welcome();
    runner.apps([
      {...mailApp, 'badge': 'Due'},
    ]);
    runner.deliver({
      'type': 'needs_user',
      'app': 'app-mail',
      'account': 'me@example.org',
      'step': {'kind': 'login', 'fields': []},
    });
    await tester.pump();
    expect(session.apps.single.badge, Badge.DUE);
    expect(session.toast, 'Mail: sign in to me@example.org.');

    runner.apps([mailApp]);
    await tester.pump(toastLife);
    expect(session.apps.single.badge, isNull);
    expect(session.toast, isNull);
  });
}
