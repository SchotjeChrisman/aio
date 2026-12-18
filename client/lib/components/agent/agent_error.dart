import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../actions/text_action.dart';

const _iconSize = 14.0;
const _textMaxLines = 2;

/// Why the agent could not answer; [AgentErrorProps.retryLabel] ("Try again") sends `retry`.
class AioAgentError extends StatelessWidget {
  const AioAgentError(this.props, {super.key, this.onRetry});

  final AgentErrorProps props;
  final VoidCallback? onRetry;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final retryLabel = props.retryLabel;
    return Row(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AioSpace.s8,
      children: [
        AioIcon(_iconOf(props.kind), size: _iconSize, colour: colours.muted),
        Expanded(
          child: Text(
            props.text,
            maxLines: _textMaxLines,
            overflow: TextOverflow.ellipsis,
            style: AioType.s12Regular.copyWith(color: colours.muted),
          ),
        ),
        if (retryLabel != null)
          AioTextAction(
            TextActionProps(label: retryLabel, tone: TextActionTone.ACCENT),
            onPress: onRetry,
          ),
      ],
    );
  }
}

String _iconOf(AgentErrorKind kind) => switch (kind) {
  AgentErrorKind.OFFLINE => 'offline',
  AgentErrorKind.PROVIDER => 'error',
  AgentErrorKind.REFUSED => 'locked',
};
