import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

/// Loads the real fonts once, so golden files show Manrope and Lucide instead of the test
/// font's boxes.
Future<void> testExecutable(FutureOr<void> Function() testMain) async {
  TestWidgetsFlutterBinding.ensureInitialized();
  await _load('Manrope', 'assets/fonts/Manrope.ttf');
  await _load('packages/lucide_icons_flutter/Lucide', 'packages/lucide_icons_flutter/assets/lucide.ttf');
  await testMain();
}

Future<void> _load(String family, String asset) async {
  await (FontLoader(family)..addFont(rootBundle.load(asset))).load();
}
