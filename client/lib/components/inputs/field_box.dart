import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';

const _activeEdgeWidth = 2.0;

/// The box most fields share: a glass fill with a hairline edge, which becomes a 2 unit
/// accent edge while the field is [active] (focused, or open for a select). The edge
/// takes its width from the inside, as in the design, so an active box is 2 units taller.
class FieldBox extends StatelessWidget {
  const FieldBox({super.key, required this.padding, required this.child, this.active = false, this.filled = true});

  final EdgeInsets padding;
  final Widget child;
  final bool active;
  final bool filled;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Container(
      padding: padding,
      decoration: BoxDecoration(
        color: filled ? colours.surface : null,
        borderRadius: BorderRadius.circular(AioRadius.s8),
        border: active ? Border.all(color: colours.accent, width: _activeEdgeWidth) : Border.all(color: colours.line),
      ),
      child: child,
    );
  }
}
