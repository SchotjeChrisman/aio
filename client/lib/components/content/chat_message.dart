import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../pressable.dart';

const _bubblePadding = EdgeInsets.symmetric(horizontal: AioSpace.s12, vertical: AioSpace.s8);
const _statusIconSize = 12.0;
const _waitingOpacity = 0.6;

/// One chat message: theirs on the left, the user's own on the right with how far it got.
/// A failed message of the user's sends `retry` when its foot is pressed.
class AioChatMessage extends StatelessWidget {
  const AioChatMessage(this.props, {super.key, this.onRetry});

  final ChatMessageProps props;
  final VoidCallback? onRetry;

  bool get _isMine => props.mine ?? false;

  /// The protocol shows the status on the user's own messages only.
  MessageStatus get _status => _isMine ? props.status ?? MessageStatus.SENT : MessageStatus.SENT;

  @override
  Widget build(BuildContext context) {
    final bubble = Flexible(child: _bubble(context));
    return Row(
      mainAxisAlignment: _isMine ? MainAxisAlignment.end : MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [bubble],
    );
  }

  Widget _bubble(BuildContext context) {
    final colours = AioTheme.of(context);
    final bubble = Container(
      padding: _bubblePadding,
      decoration: BoxDecoration(
        color: _isMine ? colours.tint : colours.surface,
        borderRadius: BorderRadius.circular(AioRadius.s14),
        border: _isMine ? null : Border.all(color: colours.line),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: _isMine ? CrossAxisAlignment.end : CrossAxisAlignment.start,
        spacing: AioSpace.s4,
        children: [
          Text(props.text, style: AioType.s14Regular.copyWith(color: colours.text)),
          _foot(colours),
        ],
      ),
    );
    if (_status == MessageStatus.WAITING) return Opacity(opacity: _waitingOpacity, child: bubble);
    return bubble;
  }

  Widget _foot(AioColours colours) {
    final (icon, words) = switch (_status) {
      MessageStatus.SENT => (null, props.time),
      MessageStatus.READ => ('done', '${props.time} · Read'),
      MessageStatus.WAITING => ('waiting', 'Waiting to send'),
      MessageStatus.FAILED => ('failed', 'Not sent · Retry'),
    };
    final foot = Row(
      mainAxisSize: MainAxisSize.min,
      spacing: AioSpace.s4,
      children: [
        if (icon != null) AioIcon(icon, size: _statusIconSize, colour: colours.muted),
        Text(words, style: AioType.s11Regular.copyWith(color: colours.muted)),
      ],
    );
    if (_status != MessageStatus.FAILED) return foot;
    return Pressable(onPress: onRetry, semanticLabel: 'Not sent, retry', builder: (_, _) => foot);
  }
}
