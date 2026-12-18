import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

/// A pressable word in a line of text ("Edit"), with no frame of its own.
class AioTextAction extends StatelessWidget {
  const AioTextAction(this.props, {super.key, this.onPress, this.statesController});

  final TextActionProps props;
  final VoidCallback? onPress;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final ink = props.tone == TextActionTone.ACCENT ? colours.accent : colours.muted;
    return Pressable(
      onPress: onPress,
      semanticLabel: props.label,
      statesController: statesController,
      builder: (context, states) => FocusRing(
        focused: states.contains(WidgetState.focused),
        radius: AioRadius.s4,
        child: Text(props.label, style: AioType.s13SemiBold.copyWith(color: ink)),
      ),
    );
  }
}
