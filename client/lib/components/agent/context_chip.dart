import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../glyphs/glyph.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _tightPadding = 3.0;
const _padding = EdgeInsets.fromLTRB(_tightPadding, _tightPadding, AioSpace.s8, _tightPadding);
const _tileSize = 20.0;
const _glyphSize = 11.0;
const _removeIconSize = 12.0;

/// What the agent was asked about; its cross sends `remove`.
class AioContextChip extends StatelessWidget {
  const AioContextChip(this.props, {super.key, this.onRemove});

  final ContextChipProps props;
  final VoidCallback? onRemove;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Container(
      padding: _padding,
      decoration: BoxDecoration(
        color: colours.surface,
        borderRadius: BorderRadius.circular(AioRadius.s8),
        border: Border.all(color: colours.line),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        spacing: AioSpace.s6,
        children: [
          Container(
            width: _tileSize,
            height: _tileSize,
            alignment: Alignment.center,
            decoration: BoxDecoration(color: colours.surface, borderRadius: BorderRadius.circular(AioRadius.s4)),
            child: AppGlyph(props.app, size: _glyphSize, ink: colours.text),
          ),
          Flexible(
            child: Text(
              props.label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: AioType.s12SemiBold.copyWith(color: colours.text),
            ),
          ),
          Pressable(
            onPress: onRemove,
            semanticLabel: 'Remove ${props.label}',
            builder: (context, states) => FocusRing(
              focused: states.contains(WidgetState.focused),
              radius: AioRadius.s2,
              child: AioIcon('close', size: _removeIconSize, colour: colours.muted),
            ),
          ),
        ],
      ),
    );
  }
}
