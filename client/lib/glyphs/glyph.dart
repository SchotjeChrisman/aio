import 'package:flutter/widgets.dart';

import 'glyph_data.g.dart';
import 'svg_path.dart';

enum GlyphTone { solid, second }

class GlyphPart {
  const GlyphPart(this.path, this.tone, {this.strokeWidth = 0});

  final String path;
  final GlyphTone tone;

  /// Zero for a filled shape.
  final double strokeWidth;
}

const _grid = 24.0;
const _secondToneOpacity = 0.4;

/// An app's two-tone glyph in [ink]; an app kind the set lacks draws a plain tile.
class AppGlyph extends StatelessWidget {
  const AppGlyph(this.app, {super.key, required this.size, required this.ink});

  final String app;
  final double size;
  final Color ink;

  @override
  Widget build(BuildContext context) {
    final parts = glyphParts[app];
    return SizedBox.square(
      dimension: size,
      child: CustomPaint(painter: parts == null ? _PlainTilePainter(ink) : _GlyphPainter(parts, ink)),
    );
  }
}

final _paths = <String, Path>{};

class _GlyphPainter extends CustomPainter {
  _GlyphPainter(this.parts, this.ink);

  final List<GlyphPart> parts;
  final Color ink;

  @override
  void paint(Canvas canvas, Size size) {
    canvas.scale(size.width / _grid);
    for (final part in parts) {
      final paint = Paint()
        ..color = part.tone == GlyphTone.second ? ink.withValues(alpha: ink.a * _secondToneOpacity) : ink
        ..isAntiAlias = true;
      if (part.strokeWidth > 0) {
        paint
          ..style = PaintingStyle.stroke
          ..strokeWidth = part.strokeWidth
          ..strokeCap = StrokeCap.round
          ..strokeJoin = StrokeJoin.round;
      }
      canvas.drawPath(_paths.putIfAbsent(part.path, () => parseSvgPath(part.path)), paint);
    }
  }

  @override
  bool shouldRepaint(_GlyphPainter old) => old.parts != parts || old.ink != ink;
}

class _PlainTilePainter extends CustomPainter {
  _PlainTilePainter(this.ink);

  final Color ink;

  @override
  void paint(Canvas canvas, Size size) {
    final inset = size.width / 6;
    final tile = RRect.fromRectAndRadius(
      Rect.fromLTWH(inset, inset, size.width - 2 * inset, size.height - 2 * inset),
      Radius.circular(size.width / 12),
    );
    canvas.drawRRect(tile, Paint()..color = ink.withValues(alpha: ink.a * _secondToneOpacity));
  }

  @override
  bool shouldRepaint(_PlainTilePainter old) => old.ink != ink;
}
