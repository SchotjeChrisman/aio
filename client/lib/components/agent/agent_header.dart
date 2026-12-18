import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _buttonSize = 32.0;
const _iconSize = 16.0;

/// The agent's title and its new-conversation button, which sends `restart`. On a phone
/// the agent is a sheet, so the header also closes it.
class AioAgentHeader extends StatelessWidget {
  const AioAgentHeader(this.props, {super.key, this.onRestart, this.onClose});

  final AgentHeaderProps props;
  final VoidCallback? onRestart;
  final VoidCallback? onClose;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Row(
      spacing: AioSpace.s2,
      children: [
        Expanded(
          child: Text(
            props.title,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: AioType.s13Bold.copyWith(color: colours.muted),
          ),
        ),
        _HeaderButton(icon: 'new-conversation', label: 'New conversation', onPress: onRestart),
        if (props.form == AgentForm.PHONE) _HeaderButton(icon: 'close', label: 'Close', onPress: onClose),
      ],
    );
  }
}

class _HeaderButton extends StatelessWidget {
  const _HeaderButton({required this.icon, required this.label, this.onPress});

  final String icon;
  final String label;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Pressable(
      onPress: onPress,
      semanticLabel: label,
      builder: (context, states) {
        final fill = states.contains(WidgetState.pressed) ? colours.tint : null;
        return FocusRing(
          focused: states.contains(WidgetState.focused),
          radius: AioRadius.s8,
          fill: fill,
          child: Container(
            width: _buttonSize,
            height: _buttonSize,
            alignment: Alignment.center,
            decoration: BoxDecoration(color: fill, borderRadius: BorderRadius.circular(AioRadius.s8)),
            child: AioIcon(icon, size: _iconSize, colour: colours.muted),
          ),
        );
      },
    );
  }
}
