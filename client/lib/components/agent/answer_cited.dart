import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import 'answer.dart';

const _maxLines = 5;
const _caretWidth = 2.0;
const _caretHeight = 14.0;

/// An answer citing its sources as `[n]`; while it streams, a caret follows the text.
/// Its link chips are its children.
class AioAnswerCited extends StatelessWidget {
  const AioAnswerCited(this.props, {super.key, this.children = const []});

  final AnswerCitedProps props;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final streaming = props.streaming ?? false;
    return AnswerBody(
      text: Text.rich(
        TextSpan(
          text: props.text,
          children: [if (streaming) WidgetSpan(alignment: PlaceholderAlignment.middle, child: _Caret(colours.text))],
        ),
        maxLines: _maxLines,
        overflow: TextOverflow.ellipsis,
        style: AioType.s13Regular.copyWith(color: colours.text),
      ),
      links: children,
    );
  }
}

class _Caret extends StatelessWidget {
  const _Caret(this.colour);

  final Color colour;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(left: AioSpace.s2),
      child: Container(
        width: _caretWidth,
        height: _caretHeight,
        decoration: BoxDecoration(color: colour, borderRadius: BorderRadius.circular(_caretWidth / 2)),
      ),
    );
  }
}
