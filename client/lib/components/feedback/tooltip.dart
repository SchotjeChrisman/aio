import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _verticalPadding = 5.0;
const _padding = EdgeInsets.symmetric(horizontal: AioSpace.s8, vertical: _verticalPadding);

/// A small accent label for a control, with its keyboard shortcut when it has one.
class AioTooltip extends StatelessWidget {
  const AioTooltip(this.props, {super.key});

  final TooltipProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final shortcut = props.shortcut;
    return Container(
      padding: _padding,
      decoration: BoxDecoration(color: colours.accent, borderRadius: BorderRadius.circular(AioRadius.s6)),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        spacing: AioSpace.s8,
        children: [
          Text(props.text, style: AioType.s12SemiBold.copyWith(color: colours.onAccent)),
          if (shortcut != null) Text(shortcut, style: AioType.s12Regular.copyWith(color: colours.onAccent)),
        ],
      ),
    );
  }
}
