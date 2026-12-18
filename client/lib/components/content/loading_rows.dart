import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';

const _rowCount = 2;
const _avatarDiameter = 32.0;
const _barHeight = 10.0;
const _shortBarWidth = 140.0;
const _longBarWidth = 200.0;
const _rowPadding = EdgeInsets.symmetric(horizontal: AioSpace.s14, vertical: AioSpace.s10);

/// Placeholder rows shown while a list loads, so the screen keeps its shape.
class AioLoadingRows extends StatelessWidget {
  const AioLoadingRows({super.key});

  @override
  Widget build(BuildContext context) {
    return Semantics(
      label: 'Loading',
      child: ExcludeSemantics(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [for (var row = 0; row < _rowCount; row++) const _PlaceholderRow()],
        ),
      ),
    );
  }
}

class _PlaceholderRow extends StatelessWidget {
  const _PlaceholderRow();

  @override
  Widget build(BuildContext context) {
    final shade = AioTheme.of(context).muted20;
    return Padding(
      padding: _rowPadding,
      child: Row(
        spacing: AioSpace.s12,
        children: [
          Container(
            width: _avatarDiameter,
            height: _avatarDiameter,
            decoration: BoxDecoration(color: shade, shape: BoxShape.circle),
          ),
          Flexible(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              spacing: AioSpace.s8,
              children: [_bar(_shortBarWidth, shade), _bar(_longBarWidth, shade)],
            ),
          ),
        ],
      ),
    );
  }

  Widget _bar(double width, Color shade) => Container(
    width: width,
    height: _barHeight,
    decoration: BoxDecoration(color: shade, borderRadius: BorderRadius.circular(AioRadius.s4)),
  );
}
