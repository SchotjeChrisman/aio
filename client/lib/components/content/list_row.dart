import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../glyphs/glyph.dart';
import '../../protocol/catalog.g.dart';
import '../basics/avatar.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _verticalPadding = 10.0;
const _leadingSize = 32.0;
const _glyphSize = 17.0;
const _openIconSize = 16.0;
const _lineGap = 1.0;

/// A row of a list: a title with an optional line under it, led by a person's avatar or an
/// app's glyph, with a chevron to open it.
class AioListRow extends StatelessWidget {
  const AioListRow(this.props, {super.key, this.onPress, this.statesController});

  final ListRowProps props;
  final VoidCallback? onPress;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final subtitle = props.subtitle;
    final leading = _leading(colours);
    return Pressable(
      onPress: onPress,
      semanticLabel: subtitle == null ? props.title : '${props.title}, $subtitle',
      statesController: statesController,
      builder: (context, states) {
        final fill = states.contains(WidgetState.pressed) ? colours.tint : null;
        return FocusRing(
          focused: states.contains(WidgetState.focused),
          radius: 0,
          fill: fill,
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: AioSpace.s14, vertical: _verticalPadding),
            decoration: BoxDecoration(
              color: fill,
              border: Border(bottom: BorderSide(color: colours.line)),
            ),
            child: Row(
              spacing: AioSpace.s12,
              children: [
                ?leading,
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
                      if (subtitle != null)
                        Text(
                          subtitle,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: AioType.s12Regular.copyWith(color: colours.muted),
                        ),
                    ],
                  ),
                ),
                AioIcon('open', size: _openIconSize, colour: colours.muted),
              ],
            ),
          ),
        );
      },
    );
  }

  /// The person's avatar wins over the app's glyph.
  Widget? _leading(AioColours colours) {
    final person = props.person;
    if (person != null) return AioAvatar(name: person, diameter: _leadingSize, style: AioType.s12SemiBold);
    final app = props.app;
    if (app == null) return null;
    return Container(
      width: _leadingSize,
      height: _leadingSize,
      alignment: Alignment.center,
      decoration: BoxDecoration(color: colours.surface, borderRadius: BorderRadius.circular(AioRadius.s6)),
      child: AppGlyph(app, size: _glyphSize, ink: colours.text),
    );
  }
}
