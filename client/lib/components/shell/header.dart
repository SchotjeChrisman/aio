import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../actions/ask_button.dart';
import '../focus_ring.dart';
import '../pressable.dart';
import 'breadcrumbs.dart';
import 'home_mark.dart';

const _phonePadding = EdgeInsets.symmetric(horizontal: AioSpace.s12, vertical: AioSpace.s8);
const _desktopPadding = EdgeInsets.fromLTRB(AioSpace.s24, 18, AioSpace.s20, AioSpace.s16);

/// The screen's top bar. On the phone it opens with the home button and, on app
/// screens, ends with the Ask button; the desktop has both in its sidebar instead.
class AioHeader extends StatelessWidget {
  const AioHeader(this.props, {super.key, this.onHome, this.onOpen, this.onAsk});

  final HeaderProps props;
  final VoidCallback? onHome;

  /// Gets the index in the trail of the earlier place pressed.
  final ValueChanged<int>? onOpen;
  final VoidCallback? onAsk;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final isDesktop = props.place == HeaderPlace.DESKTOP;
    final showsAsk = props.place == HeaderPlace.APP || props.place == HeaderPlace.DEEP;
    final note = props.note;
    return Padding(
      padding: isDesktop ? _desktopPadding : _phonePadding,
      child: Row(
        spacing: AioSpace.s4,
        children: [
          if (!isDesktop) ...[_HomeButton(onPress: onHome), const SizedBox(width: AioSpace.s4)],
          Expanded(
            child: AioBreadcrumbs(BreadcrumbsProps(trail: [...?props.trail, props.title]), onOpen: onOpen),
          ),
          if (note != null) Text(note, style: AioType.s13SemiBold.copyWith(color: colours.muted)),
          if (showsAsk) ...[const SizedBox(width: AioSpace.s8), AioAskButton(onPress: onAsk)],
        ],
      ),
    );
  }
}

class _HomeButton extends StatelessWidget {
  const _HomeButton({this.onPress});

  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Pressable(
      onPress: onPress,
      semanticLabel: 'Home',
      builder: (context, states) {
        final focused = states.contains(WidgetState.focused);
        final fill = states.contains(WidgetState.pressed) ? colours.tint : null;
        return FocusRing(
          focused: focused,
          radius: homeMarkRadius,
          fill: fill,
          child: HomeMark(fill: fill, hasEdge: !focused),
        );
      },
    );
  }
}
