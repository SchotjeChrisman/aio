import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'client_screens_test.dart' show draw, openAppThread, startClient;

/// The desktop shell with an opened thread, at the approved screens' 1440 wide, in both
/// themes, to set beside the design's "Opened mail".
void main() {
  for (final brightness in Brightness.values) {
    testWidgets('the opened mail on the desktop in the ${brightness.name} theme', (tester) async {
      tester.platformDispatcher.platformBrightnessTestValue = brightness;
      addTearDown(tester.platformDispatcher.clearPlatformBrightnessTestValue);
      final (:runner, link: _, session: _) = await startClient(tester);
      await openAppThread(tester, runner);
      await draw(tester);
      await expectLater(find.byType(WidgetsApp), matchesGoldenFile('goldens/desktop_opened_mail_${brightness.name}.png'));
    });
  }
}
