import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../pressable.dart';

const _padding = EdgeInsets.symmetric(horizontal: AioSpace.s14, vertical: AioSpace.s10);

/// A short-lived message in the accent colour; its optional action ("Undo") sends `press`.
class AioToast extends StatelessWidget {
  const AioToast(this.props, {super.key, this.onPress});

  final ToastProps props;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final action = props.action;
    return Semantics(
      container: true,
      liveRegion: true,
      child: Container(
        padding: _padding,
        decoration: BoxDecoration(color: colours.accent, borderRadius: BorderRadius.circular(AioRadius.s8)),
        child: Row(
          spacing: AioSpace.s16,
          children: [
            Expanded(
              child: Text(
                props.text,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: AioType.s13Regular.copyWith(color: colours.onAccent),
              ),
            ),
            if (action != null) _action(action, colours),
          ],
        ),
      ),
    );
  }

  Widget _action(String label, AioColours colours) {
    return Pressable(
      onPress: onPress,
      semanticLabel: label,
      builder: (context, states) {
        // The focus ring's accent would vanish on the accent toast, so focus underlines instead.
        final focused = states.contains(WidgetState.focused);
        final pressed = states.contains(WidgetState.pressed);
        return Text(
          label,
          style: AioType.s13Bold.copyWith(
            color: pressed ? colours.onAccent40 : colours.onAccent,
            decoration: focused ? TextDecoration.underline : null,
            decorationColor: colours.onAccent,
          ),
        );
      },
    );
  }
}
