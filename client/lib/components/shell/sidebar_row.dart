import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../basics/app_icon.dart';
import '../focus_ring.dart';
import '../pressable.dart';
import 'home_mark.dart';

const _padding = EdgeInsets.symmetric(horizontal: AioSpace.s8, vertical: 5);

/// A row of the desktop sidebar: an app, or Home when it names none; tinted while open.
class AioSidebarRow extends StatelessWidget {
  const AioSidebarRow(this.props, {super.key, this.onPress, this.statesController});

  final SidebarRowProps props;
  final VoidCallback? onPress;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final isOpen = props.open ?? false;
    final app = props.app;
    return Semantics(
      selected: isOpen,
      child: Pressable(
        onPress: onPress,
        semanticLabel: props.label,
        statesController: statesController,
        builder: (context, states) {
          final fill = isOpen || states.contains(WidgetState.pressed) ? colours.tint : null;
          return FocusRing(
            focused: states.contains(WidgetState.focused),
            radius: AioRadius.s8,
            fill: fill,
            child: Container(
              padding: _padding,
              decoration: BoxDecoration(color: fill, borderRadius: BorderRadius.circular(AioRadius.s8)),
              child: Row(
                spacing: AioSpace.s10,
                children: [
                  if (app == null)
                    const HomeMark()
                  else
                    AioAppIcon(
                      AppIconProps(app: app, size: AppIconSize.SMALL, badge: props.badge),
                      isOpen: isOpen,
                    ),
                  Expanded(
                    child: Text(
                      props.label,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: AioType.s14SemiBold.copyWith(color: colours.text),
                    ),
                  ),
                ],
              ),
            ),
          );
        },
      ),
    );
  }
}
