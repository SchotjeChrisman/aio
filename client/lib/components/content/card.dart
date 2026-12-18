import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _padding = EdgeInsets.fromLTRB(AioSpace.s14, AioSpace.s12, AioSpace.s14, AioSpace.s8);

/// A titled glass card with an optional note beside the title; its rows are its [children].
class AioCard extends StatelessWidget {
  const AioCard(this.props, {super.key, this.children = const []});

  final CardProps props;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final note = props.note;
    return Container(
      padding: _padding,
      decoration: BoxDecoration(
        color: colours.surface,
        borderRadius: BorderRadius.circular(AioRadius.s10),
        border: Border.all(color: colours.line),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: AioSpace.s6,
        children: [
          Row(
            spacing: AioSpace.s8,
            children: [
              Expanded(
                child: Text(
                  props.title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: AioType.s14Bold.copyWith(color: colours.text),
                ),
              ),
              if (note != null) Text(note, style: AioType.s12Regular.copyWith(color: colours.muted)),
            ],
          ),
          ...children,
        ],
      ),
    );
  }
}
