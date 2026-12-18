import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../basics/app_icon.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _padding = EdgeInsets.symmetric(horizontal: AioSpace.s2, vertical: AioSpace.s4);

/// An app in the phone's app drawer, badged when something waits in it.
class AioDrawerRow extends StatelessWidget {
  const AioDrawerRow(this.props, {super.key, this.onPress, this.statesController});

  final DrawerRowProps props;
  final VoidCallback? onPress;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Pressable(
      onPress: onPress,
      semanticLabel: props.label,
      statesController: statesController,
      builder: (context, states) => FocusRing(
        focused: states.contains(WidgetState.focused),
        radius: AioRadius.s8,
        child: Padding(
          padding: _padding,
          child: Row(
            spacing: AioSpace.s12,
            children: [
              AioAppIcon(AppIconProps(app: props.app, badge: props.badge, size: AppIconSize.SMALL)),
              Expanded(
                child: Text(
                  props.label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: AioType.s15SemiBold.copyWith(color: colours.text),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
