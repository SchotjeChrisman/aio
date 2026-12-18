import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _label = 'Ask';
const _edgeWidth = 1.5;
const _faceRadius = AioRadius.s8;
const _outerRadius = _faceRadius + _edgeWidth;

/// The way into the agent: a plain face inside the agent's three-colour edge.
class AioAskButton extends StatelessWidget {
  const AioAskButton({super.key, this.onPress, this.statesController});

  final VoidCallback? onPress;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Pressable(
      onPress: onPress,
      semanticLabel: _label,
      statesController: statesController,
      builder: (context, states) => FocusRing(
        focused: states.contains(WidgetState.focused),
        radius: _outerRadius,
        child: Container(
          padding: const EdgeInsets.all(_edgeWidth),
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(_outerRadius),
            gradient: LinearGradient(
              begin: Alignment.topLeft,
              end: Alignment.bottomRight,
              colors: [colours.agentGold, colours.agentMaroon, colours.agentNavy],
            ),
          ),
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: AioSpace.s12, vertical: AioSpace.s6),
            decoration: BoxDecoration(
              color: states.contains(WidgetState.pressed) ? colours.tint : colours.field,
              borderRadius: BorderRadius.circular(_faceRadius),
            ),
            child: Text(_label, style: AioType.s13SemiBold.copyWith(color: colours.text)),
          ),
        ),
      ),
    );
  }
}
