import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _verticalPadding = 9.0;
const _maxLines = 3;

/// What the user asked the agent.
class AioPrompt extends StatelessWidget {
  const AioPrompt(this.props, {super.key});

  final PromptProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Container(
      width: double.infinity,
      padding: const EdgeInsets.symmetric(horizontal: AioSpace.s12, vertical: _verticalPadding),
      decoration: BoxDecoration(color: colours.tint, borderRadius: BorderRadius.circular(AioRadius.s8)),
      child: Text(
        props.text,
        maxLines: _maxLines,
        overflow: TextOverflow.ellipsis,
        style: AioType.s13Regular.copyWith(color: colours.text),
      ),
    );
  }
}
