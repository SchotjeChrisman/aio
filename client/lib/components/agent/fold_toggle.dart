import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _iconSize = 14.0;

/// The line that folds a part of the conversation open and shut: an icon, a muted label and
/// a chevron pointing where the fold goes.
class FoldToggle extends StatelessWidget {
  const FoldToggle({
    super.key,
    required this.icon,
    required this.label,
    required this.labelStyle,
    required this.isOpen,
    required this.onPress,
    this.statesController,
  });

  final String icon;
  final String label;
  final TextStyle labelStyle;
  final bool isOpen;
  final VoidCallback onPress;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Semantics(
      expanded: isOpen,
      child: Pressable(
        onPress: onPress,
        semanticLabel: label,
        statesController: statesController,
        builder: (context, states) => FocusRing(
          focused: states.contains(WidgetState.focused),
          radius: AioRadius.s4,
          child: Row(
            spacing: AioSpace.s8,
            children: [
              AioIcon(icon, size: _iconSize, colour: colours.muted),
              Expanded(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: labelStyle.copyWith(color: colours.muted),
                ),
              ),
              AioIcon(isOpen ? 'expand' : 'open', size: _iconSize, colour: colours.muted),
            ],
          ),
        ),
      ),
    );
  }
}
