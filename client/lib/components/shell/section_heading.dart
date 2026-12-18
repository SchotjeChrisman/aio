import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _padding = EdgeInsets.only(top: AioSpace.s20, bottom: AioSpace.s10);

/// The name of a group on a screen, with an optional action ("Edit") at its end.
class AioSectionHeading extends StatelessWidget {
  const AioSectionHeading(this.props, {super.key, this.onPress});

  final SectionHeadingProps props;

  /// Sent by the action.
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final action = props.action;
    return Padding(
      padding: _padding,
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Semantics(
            header: true,
            child: Text(props.text, style: AioType.s13Bold.copyWith(color: colours.muted)),
          ),
          if (action != null)
            Pressable(
              onPress: onPress,
              semanticLabel: action,
              builder: (context, states) => FocusRing(
                focused: states.contains(WidgetState.focused),
                radius: AioRadius.s4,
                child: Text(action, style: AioType.s12Regular.copyWith(color: colours.muted)),
              ),
            ),
        ],
      ),
    );
  }
}
