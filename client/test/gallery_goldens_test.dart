import 'package:aio_client/gallery/specimen.dart';
import 'package:aio_client/gallery/specimens.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

const _surface = Size(1400, 3000);

/// Wide enough for the widest variants side by side, narrow enough that rows wrap as on a
/// desktop screen.
const _sheetWidth = 1400.0;

void main() {
  for (final specimen in allSpecimens) {
    testWidgets('${specimen.name} looks as approved', (tester) async {
      tester.view.physicalSize = _surface;
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      // The design's shadows are soft; flutter_test draws them as hard bands unless told not
      // to, and wants the flag back before the test ends.
      debugDisableShadows = false;
      try {
        await _expectLooksApproved(tester, specimen);
      } finally {
        debugDisableShadows = true;
      }
    });
  }
}

Future<void> _expectLooksApproved(WidgetTester tester, Specimen specimen) async {
  await tester.pumpWidget(
    Directionality(
      textDirection: TextDirection.ltr,
      child: Align(
        alignment: Alignment.topLeft,
        child: SizedBox(
          width: _sheetWidth,
          child: RepaintBoundary(child: SpecimenSheet(specimen)),
        ),
      ),
    ),
  );

  await expectLater(find.byType(SpecimenSheet), matchesGoldenFile('goldens/${_fileName(specimen.name)}.png'));
}

String _fileName(String name) => name.toLowerCase().replaceAll(RegExp(r'[^a-z0-9]+'), '_');
