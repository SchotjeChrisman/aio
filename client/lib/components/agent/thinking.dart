import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';

const _dotDiameter = 6.0;

/// The agent at work before its first word. Its props are empty, so it takes none.
class AioThinking extends StatelessWidget {
  const AioThinking({super.key});

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Row(
      mainAxisSize: MainAxisSize.min,
      spacing: AioSpace.s8,
      children: [
        Row(
          mainAxisSize: MainAxisSize.min,
          spacing: AioSpace.s4,
          children: [
            for (final colour in [colours.muted, colours.muted67, colours.muted33]) _Dot(colour),
          ],
        ),
        Text('Thinking', style: AioType.s12Regular.copyWith(color: colours.muted)),
      ],
    );
  }
}

class _Dot extends StatelessWidget {
  const _Dot(this.colour);

  final Color colour;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: _dotDiameter,
      height: _dotDiameter,
      decoration: BoxDecoration(color: colour, shape: BoxShape.circle),
    );
  }
}
