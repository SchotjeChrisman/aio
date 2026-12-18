import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

/// One of the agent's links to a normal screen; it sends `press`.
class AioLinkChip extends StatelessWidget {
  const AioLinkChip(this.props, {super.key, this.onPress, this.statesController});

  final LinkChipProps props;
  final VoidCallback? onPress;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Pressable(
      onPress: onPress,
      semanticLabel: props.label,
      statesController: statesController,
      builder: (context, states) {
        final fill = states.contains(WidgetState.pressed) ? colours.tint : colours.surface;
        final focused = states.contains(WidgetState.focused);
        return FocusRing(
          focused: focused,
          radius: AioRadius.s8,
          fill: fill,
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: AioSpace.s10, vertical: AioSpace.s6),
            decoration: BoxDecoration(
              color: fill,
              borderRadius: BorderRadius.circular(AioRadius.s8),
              border: focused ? null : Border.all(color: colours.line),
            ),
            child: Text(props.label, style: AioType.s12SemiBold.copyWith(color: colours.text)),
          ),
        );
      },
    );
  }
}
