import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _iconSize = 16.0;

class AioButton extends StatelessWidget {
  const AioButton(this.props, {super.key, this.onPress, this.statesController});

  final ButtonProps props;
  final VoidCallback? onPress;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final disabled = props.disabled ?? false;
    return Pressable(
      onPress: onPress,
      disabled: disabled,
      semanticLabel: props.label,
      statesController: statesController,
      builder: (context, states) {
        final look = _ButtonLook.of(props.kind, colours, states);
        final icon = props.icon;
        final focused = states.contains(WidgetState.focused);
        return FocusRing(
          focused: focused,
          radius: AioRadius.s8,
          fill: look.fill,
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: AioSpace.s14, vertical: AioSpace.s8),
            decoration: BoxDecoration(
              color: look.fill,
              borderRadius: BorderRadius.circular(AioRadius.s8),
              border: look.edge == null || focused ? null : Border.all(color: look.edge!),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              spacing: AioSpace.s8,
              children: [
                if (icon != null) AioIcon(icon, size: _iconSize, colour: look.ink),
                Text(props.label, style: AioType.s13SemiBold.copyWith(color: look.ink)),
              ],
            ),
          ),
        );
      },
    );
  }
}

class _ButtonLook {
  const _ButtonLook(this.fill, this.ink, this.edge);

  final Color? fill;
  final Color ink;
  final Color? edge;

  factory _ButtonLook.of(ButtonKind kind, AioColours colours, Set<WidgetState> states) {
    final pressed = states.contains(WidgetState.pressed);
    final disabled = states.contains(WidgetState.disabled);
    return switch (kind) {
      ButtonKind.PRIMARY => _ButtonLook(
        disabled ? colours.new40 : (pressed ? colours.newPressed : colours.newColour),
        disabled ? colours.onAccent40 : colours.onAccent,
        null,
      ),
      ButtonKind.DESTRUCTIVE => _ButtonLook(
        disabled ? colours.accent40 : (pressed ? colours.accentPressed : colours.accent),
        disabled ? colours.onAccent40 : colours.onAccent,
        null,
      ),
      ButtonKind.SECONDARY => _ButtonLook(
        pressed ? colours.tint : colours.surface,
        disabled ? colours.text40 : colours.text,
        colours.line,
      ),
      ButtonKind.QUIET => _ButtonLook(pressed ? colours.tint : null, disabled ? colours.text40 : colours.text, null),
    };
  }
}
