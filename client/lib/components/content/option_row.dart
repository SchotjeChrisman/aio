import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../glyphs/glyph.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _iconSize = 32.0;
const _glyphSize = 17.0;
const _lineGap = 1.0;

/// A choice to add or remove, such as a widget in "Edit widgets"; its action sends `press`.
class AioOptionRow extends StatelessWidget {
  const AioOptionRow(this.props, {super.key, this.onPress, this.statesController});

  final OptionRowProps props;
  final VoidCallback? onPress;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: AioSpace.s14, vertical: AioSpace.s8),
      child: Row(
        spacing: AioSpace.s12,
        children: [
          Container(
            width: _iconSize,
            height: _iconSize,
            alignment: Alignment.center,
            decoration: BoxDecoration(color: colours.surface, borderRadius: BorderRadius.circular(AioRadius.s6)),
            child: AppGlyph(props.app, size: _glyphSize, ink: colours.text),
          ),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              spacing: _lineGap,
              children: [
                Text(
                  props.title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: AioType.s14SemiBold.copyWith(color: colours.text),
                ),
                Text(
                  props.subtitle,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: AioType.s12Regular.copyWith(color: colours.muted),
                ),
              ],
            ),
          ),
          _action(colours),
        ],
      ),
    );
  }

  Widget _action(AioColours colours) {
    final ink = props.action == OptionRowAction.ADD ? colours.accent : colours.muted;
    return Pressable(
      onPress: onPress,
      semanticLabel: '${props.actionLabel} ${props.title}',
      statesController: statesController,
      builder: (context, states) => FocusRing(
        focused: states.contains(WidgetState.focused),
        radius: AioRadius.s4,
        child: Text(props.actionLabel, style: AioType.s13SemiBold.copyWith(color: ink)),
      ),
    );
  }
}
