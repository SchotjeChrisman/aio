import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../basics/avatar.dart';

/// The room a mail leaves on the side away from its sender, so own mails stand apart.
const _indent = 44.0;
const _padding = EdgeInsets.fromLTRB(AioSpace.s16, AioSpace.s12, AioSpace.s16, AioSpace.s14);
const _avatarDiameter = 32.0;
const _lineGap = 1.0;
const _bodyMaxLines = 6;

/// One mail of a thread: who sent it to whom and when, its body, and its attachments as
/// [children]. The user's own mails sit to the right on a tint.
class AioMail extends StatelessWidget {
  const AioMail(this.props, {super.key, this.children = const []});

  final MailProps props;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final own = props.own ?? false;
    final card = Container(
      padding: _padding,
      decoration: BoxDecoration(
        color: own ? colours.tint : colours.surface,
        borderRadius: BorderRadius.circular(AioRadius.s10),
        border: own ? null : Border.all(color: colours.line),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AioSpace.s10,
        children: [
          _MailHead(props),
          // ponytail: plain text until the sanitised HTML body has a renderer.
          Text(
            props.body,
            maxLines: _bodyMaxLines,
            overflow: TextOverflow.ellipsis,
            style: AioType.s15RegularParagraph.copyWith(color: colours.text),
          ),
          ...children,
        ],
      ),
    );
    return Padding(
      padding: own ? const EdgeInsets.only(left: _indent) : const EdgeInsets.only(right: _indent),
      child: card,
    );
  }
}

class _MailHead extends StatelessWidget {
  const _MailHead(this.props);

  final MailProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final muted = AioType.s12Regular.copyWith(color: colours.muted);
    return Row(
      spacing: AioSpace.s10,
      children: [
        AioAvatar(name: props.sender, diameter: _avatarDiameter, style: AioType.s12SemiBold),
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            spacing: _lineGap,
            children: [
              Row(
                crossAxisAlignment: CrossAxisAlignment.baseline,
                textBaseline: TextBaseline.alphabetic,
                spacing: AioSpace.s8,
                children: [
                  Text(props.sender, style: AioType.s14Bold.copyWith(color: colours.text)),
                  Expanded(
                    child: Text(props.address, maxLines: 1, overflow: TextOverflow.ellipsis, style: muted),
                  ),
                ],
              ),
              Text(props.recipients, maxLines: 1, overflow: TextOverflow.ellipsis, style: muted),
            ],
          ),
        ),
        Text(props.time, style: muted),
      ],
    );
  }
}
