import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _ruleThickness = 1.0;

/// The day between chat messages, ruled out to both sides: "Yesterday".
class AioDaySeparator extends StatelessWidget {
  const AioDaySeparator(this.props, {super.key});

  final DaySeparatorProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final rule = Expanded(
      child: Container(height: _ruleThickness, color: colours.line),
    );
    return Row(
      spacing: AioSpace.s10,
      children: [
        rule,
        Text(props.text, style: AioType.s11SemiBold.copyWith(color: colours.muted)),
        rule,
      ],
    );
  }
}
