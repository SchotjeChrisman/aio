import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _iconSize = 14.0;

/// One thing the agent is doing or has done.
class AioAgentStep extends StatelessWidget {
  const AioAgentStep(this.props, {super.key});

  final AgentStepProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final done = props.done ?? false;
    return Row(
      spacing: AioSpace.s8,
      children: [
        AioIcon(done ? 'done' : 'working', size: _iconSize, colour: colours.muted),
        Expanded(
          child: Text(
            props.text,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: AioType.s12Regular.copyWith(color: colours.muted),
          ),
        ),
      ],
    );
  }
}
