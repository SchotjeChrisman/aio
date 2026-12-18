import 'dart:ui';

import 'package:aio_client/glyphs/glyph_data.g.dart';
import 'package:aio_client/glyphs/svg_path.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('absolute and relative lines end where SVG says', () {
    final path = parseSvgPath('M2 2h10v4H2z m1 1l4 0');
    expect(path.getBounds(), const Rect.fromLTRB(2, 2, 12, 6));
  });

  test('numbers may touch: signs and dots start a new number', () {
    final packed = parseSvgPath('M3 7a2 2 0 0 1 2-2h14v.6l-9 6.2l-9-6.2z');
    final spaced = parseSvgPath('M3 7a2 2 0 0 1 2 -2h14v0.6l-9 6.2l-9 -6.2z');
    expect(_outline(packed), _outline(spaced));
  });

  test('arc flags may touch the next number', () {
    final spaced = parseSvgPath('M0 0a1 1 0 0 1 2 0').getBounds();
    final packed = parseSvgPath('M0 0a1 1 0 012 0').getBounds();
    expect(packed, spaced);
  });

  test('a smooth curve reflects the last control point', () {
    final smooth = parseSvgPath('M0 0C0 10 10 10 10 0S20 -10 20 0').getBounds();
    final explicit = parseSvgPath('M0 0C0 10 10 10 10 0C10 -10 20 -10 20 0').getBounds();
    expect(smooth, explicit);
  });

  test('data without a command first is refused', () {
    expect(() => parseSvgPath('2 2 L4 4'), throwsFormatException);
  });

  test('a number after closing the path is refused', () {
    expect(() => parseSvgPath('M0 0h2v2z 5'), throwsFormatException);
  });

  test('every app glyph reads and stays on its 24 grid', () {
    expect(glyphParts.length, 60);
    for (final MapEntry(key: app, value: parts) in glyphParts.entries) {
      for (final part in parts) {
        final bounds = _outline(parseSvgPath(part.path));
        expect(bounds.width + bounds.height, greaterThan(0), reason: '$app has a part that draws nothing');
        expect(const Rect.fromLTRB(-0.5, -0.5, 24.5, 24.5).contains(bounds.topLeft), isTrue, reason: app);
        expect(const Rect.fromLTRB(-0.5, -0.5, 24.5, 24.5).contains(bounds.bottomRight), isTrue, reason: app);
      }
    }
  });
}

/// The path's tight bounds, from points along its outline: [Path.getBounds] also counts
/// curve control points, which lie outside the drawing.
Rect _outline(Path path) {
  const steps = 64;
  var bounds = Rect.zero;
  var first = true;
  for (final metric in path.computeMetrics()) {
    for (var step = 0; step <= steps; step++) {
      final point = metric.getTangentForOffset(metric.length * step / steps)!.position;
      final dot = Rect.fromLTWH(point.dx, point.dy, 0, 0);
      bounds = first ? dot : bounds.expandToInclude(dot);
      first = false;
    }
  }
  return Rect.fromLTRB(
    (bounds.left * 100).round() / 100,
    (bounds.top * 100).round() / 100,
    (bounds.right * 100).round() / 100,
    (bounds.bottom * 100).round() / 100,
  );
}
