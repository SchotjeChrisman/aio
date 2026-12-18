import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _side = 32.0;
const _iconSize = 16.0;

class AioIconButton extends StatelessWidget {
  const AioIconButton(this.props, {super.key, this.onPress, this.statesController});

  final IconButtonProps props;
  final VoidCallback? onPress;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final isOutlined = props.kind == IconButtonKind.OUTLINED;
    return Pressable(
      onPress: onPress,
      disabled: props.disabled ?? false,
      semanticLabel: props.label,
      statesController: statesController,
      builder: (context, states) {
        final focused = states.contains(WidgetState.focused);
        final fill = states.contains(WidgetState.pressed) ? colours.tint : null;
        final ink = states.contains(WidgetState.disabled) ? colours.muted40 : colours.muted;
        return FocusRing(
          focused: focused,
          radius: AioRadius.s8,
          fill: fill,
          child: Container(
            width: _side,
            height: _side,
            alignment: Alignment.center,
            decoration: BoxDecoration(
              color: fill,
              borderRadius: BorderRadius.circular(AioRadius.s8),
              border: isOutlined && !focused ? Border.all(color: colours.line) : null,
            ),
            child: AioIcon(props.icon, size: _iconSize, colour: ink),
          ),
        );
      },
    );
  }
}
