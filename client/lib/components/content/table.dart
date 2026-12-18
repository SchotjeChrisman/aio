import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _cellPadding = EdgeInsets.symmetric(vertical: AioSpace.s8);
const _columnGap = AioSpace.s8;

/// A small table in a card: a muted heading row, then one ruled row per entry.
class AioTable extends StatelessWidget {
  const AioTable(this.props, {super.key});

  final TableProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final rule = BoxDecoration(
      border: Border(bottom: BorderSide(color: colours.line)),
    );
    return Container(
      decoration: BoxDecoration(
        color: colours.surface,
        borderRadius: BorderRadius.circular(AioRadius.s10),
        border: Border.all(color: colours.line),
      ),
      child: Table(
        // Each column gets its widest cell, and the room left over is shared out evenly.
        defaultColumnWidth: const IntrinsicColumnWidth(flex: 1),
        children: [
          TableRow(
            decoration: rule,
            children: _cells(props.columns, AioType.s12SemiBold.copyWith(color: colours.muted)),
          ),
          for (final row in props.rows)
            TableRow(
              decoration: rule,
              children: _cells(row, AioType.s13Regular.copyWith(color: colours.text)),
            ),
        ],
      ),
    );
  }

  /// One cell per column, so a short row still fills the table.
  List<Widget> _cells(List<String> texts, TextStyle style) {
    final lastColumn = props.columns.length - 1;
    return [
      for (var column = 0; column <= lastColumn; column++)
        Padding(
          padding: _cellPadding.copyWith(
            left: column == 0 ? AioSpace.s12 : _columnGap / 2,
            right: column == lastColumn ? AioSpace.s12 : _columnGap / 2,
          ),
          child: Text(
            column < texts.length ? texts[column] : '',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: style,
          ),
        ),
    ];
  }
}
