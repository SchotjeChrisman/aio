import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../actions/text_action.dart';

const _iconSize = 14.0;

/// One line on what waits in the outbox; when sending failed, a Retry action that sends `retry`.
class AioOutboxStatus extends StatelessWidget {
  const AioOutboxStatus(this.props, {super.key, this.onRetry});

  final OutboxStatusProps props;
  final VoidCallback? onRetry;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final failed = props.failed ?? false;
    return Row(
      spacing: AioSpace.s6,
      children: [
        AioIcon(failed ? 'failed' : 'waiting', size: _iconSize, colour: colours.muted),
        Expanded(
          child: Text(
            props.text,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: AioType.s12Regular.copyWith(color: colours.muted),
          ),
        ),
        if (failed)
          AioTextAction(
            TextActionProps(label: 'Retry', tone: TextActionTone.ACCENT),
            onPress: onRetry,
          ),
      ],
    );
  }
}
