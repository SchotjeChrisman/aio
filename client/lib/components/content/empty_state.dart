import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _iconSize = 24.0;

/// What a list shows when there is nothing in it: a mark, a title and a line of help.
class AioEmptyState extends StatelessWidget {
  const AioEmptyState(this.props, {super.key});

  final EmptyStateProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: AioSpace.s16, vertical: AioSpace.s28),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        spacing: AioSpace.s8,
        children: [
          AioIcon('success', size: _iconSize, colour: colours.muted),
          Text(props.title, style: AioType.s14SemiBold.copyWith(color: colours.text)),
          // As approved, the help line fills the width and starts at its left edge.
          SizedBox(
            width: double.infinity,
            child: Text(
              props.text,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: AioType.s13Regular.copyWith(color: colours.muted),
            ),
          ),
        ],
      ),
    );
  }
}
