import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _maxLines = 4;

/// The agent's answer in plain text, never markdown; its link chips are its children.
class AioAnswer extends StatelessWidget {
  const AioAnswer(this.props, {super.key, this.children = const []});

  final AnswerProps props;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return AnswerBody(
      text: Text(
        props.text,
        maxLines: _maxLines,
        overflow: TextOverflow.ellipsis,
        style: AioType.s13Regular.copyWith(color: colours.text),
      ),
      links: children,
    );
  }
}

/// The layout every kind of answer shares: its text, then its link chips.
class AnswerBody extends StatelessWidget {
  const AnswerBody({super.key, required this.text, required this.links});

  final Widget text;
  final List<Widget> links;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AioSpace.s10,
      children: [
        text,
        if (links.isNotEmpty) Wrap(spacing: AioSpace.s6, runSpacing: AioSpace.s6, children: links),
      ],
    );
  }
}
