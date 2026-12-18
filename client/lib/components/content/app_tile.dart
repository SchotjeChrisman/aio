import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../glyphs/glyph.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _tileWidth = 72.0;
const _iconSize = 48.0;
const _glyphSize = 26.0;
const _badgeDiameter = 12.0;
const _badgeEdgeWidth = 2.0;

/// The badge sits on the icon's top right corner, partly outside it.
const _badgeOffset = Offset(39, -3);

/// An app on the launcher: its glyph on a glass square with its name under it, and a dot
/// when something is new or due.
class AioAppTile extends StatelessWidget {
  const AioAppTile(this.props, {super.key, this.onPress, this.statesController});

  final AppTileProps props;
  final VoidCallback? onPress;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final badge = props.badge;
    return Pressable(
      onPress: onPress,
      semanticLabel: props.label,
      statesController: statesController,
      builder: (context, states) {
        final fill = states.contains(WidgetState.pressed) ? colours.tint : colours.surface;
        return SizedBox(
          width: _tileWidth,
          child: Column(
            spacing: AioSpace.s6,
            children: [
              FocusRing(
                focused: states.contains(WidgetState.focused),
                radius: AioRadius.s10,
                fill: fill,
                child: Stack(
                  clipBehavior: Clip.none,
                  children: [
                    Container(
                      width: _iconSize,
                      height: _iconSize,
                      alignment: Alignment.center,
                      decoration: BoxDecoration(color: fill, borderRadius: BorderRadius.circular(AioRadius.s10)),
                      child: AppGlyph(props.app, size: _glyphSize, ink: colours.text),
                    ),
                    if (badge != null) Positioned(left: _badgeOffset.dx, top: _badgeOffset.dy, child: _Badge(badge)),
                  ],
                ),
              ),
              Text(
                props.label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: AioType.s11Regular.copyWith(color: colours.muted),
              ),
            ],
          ),
        );
      },
    );
  }
}

class _Badge extends StatelessWidget {
  const _Badge(this.badge);

  final Badge badge;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Container(
      width: _badgeDiameter,
      height: _badgeDiameter,
      decoration: BoxDecoration(
        color: badge == Badge.NEW ? colours.newColour : colours.due,
        shape: BoxShape.circle,
        border: Border.all(color: colours.field, width: _badgeEdgeWidth),
      ),
    );
  }
}
