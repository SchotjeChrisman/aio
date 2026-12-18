import 'package:flutter/widgets.dart';

import '../../design/tokens.g.dart';

const _padding = EdgeInsets.fromLTRB(AioSpace.s16, AioSpace.s14, AioSpace.s16, AioSpace.s16);

/// What the agent's sheet and panel share: the header on top, the ask field at the bottom
/// and the conversation scrolling between them.
class ConversationFrame extends StatelessWidget {
  const ConversationFrame({
    super.key,
    required this.decoration,
    required this.conversationGap,
    required this.header,
    required this.conversation,
    required this.askField,
  });

  final BoxDecoration decoration;
  final double conversationGap;
  final Widget header;
  final List<Widget> conversation;
  final Widget askField;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: _padding,
      decoration: decoration,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: AioSpace.s14,
        children: [
          header,
          Expanded(
            child: SingleChildScrollView(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                spacing: conversationGap,
                children: conversation,
              ),
            ),
          ),
          askField,
        ],
      ),
    );
  }
}
