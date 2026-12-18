import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import 'conversation_frame.dart';

/// The agent over a phone screen; the conversation is its [children], between its
/// [header] (an Agent header) and its [askField] (an Ask field). Its props are empty, so it takes none.
class AioAgentSheet extends StatelessWidget {
  const AioAgentSheet({super.key, required this.header, required this.askField, this.children = const []});

  final Widget header;
  final Widget askField;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return ConversationFrame(
      decoration: BoxDecoration(
        color: colours.field,
        borderRadius: const BorderRadius.vertical(top: Radius.circular(AioRadius.s14)),
      ),
      conversationGap: AioSpace.s14,
      header: header,
      conversation: children,
      askField: askField,
    );
  }
}
