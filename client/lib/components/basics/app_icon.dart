import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../glyphs/glyph.dart';
import '../../protocol/catalog.g.dart';
import 'state_dot.dart';

const _badgeDiameter = 12.0;
const _badgeRing = 2.0;

/// How far the badge reaches past the icon's top and right edges.
const _badgeOverhang = 3.0;

/// An app's glyph on a glass square, with a badge when something waits in it.
class AioAppIcon extends StatelessWidget {
  const AioAppIcon(this.props, {super.key, this.isOpen = false});

  final AppIconProps props;

  /// The sidebar's look for the app on screen: the square in accent.
  final bool isOpen;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final (side, radius, glyphSize) = switch (props.size) {
      AppIconSize.SMALL => (32.0, AioRadius.s6, 17.0),
      AppIconSize.LARGE => (48.0, AioRadius.s10, 26.0),
    };
    final badge = props.badge;
    return Stack(
      clipBehavior: Clip.none,
      children: [
        Container(
          width: side,
          height: side,
          alignment: Alignment.center,
          decoration: BoxDecoration(
            color: isOpen ? colours.accent : colours.surface,
            borderRadius: BorderRadius.circular(radius),
          ),
          child: AppGlyph(props.app, size: glyphSize, ink: isOpen ? colours.onAccent : colours.text),
        ),
        if (badge != null)
          Positioned(left: side - _badgeDiameter + _badgeOverhang, top: -_badgeOverhang, child: _Badge(badge)),
      ],
    );
  }
}

/// The state dot in a ring of the field colour, so it stands clear of the square.
class _Badge extends StatelessWidget {
  const _Badge(this.state);

  final Badge state;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: _badgeDiameter,
      height: _badgeDiameter,
      padding: const EdgeInsets.all(_badgeRing),
      decoration: BoxDecoration(color: AioTheme.of(context).field, shape: BoxShape.circle),
      child: AioStateDot(state),
    );
  }
}
