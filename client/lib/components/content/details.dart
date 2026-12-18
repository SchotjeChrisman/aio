import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _labelWidth = 72.0;

/// Labelled values, one per ruled row: "Mail  mara@lind.example".
class AioDetails extends StatelessWidget {
  const AioDetails(this.props, {super.key});

  final DetailsProps props;

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [for (final row in props.rows) _DetailRow(row)],
    );
  }
}

class _DetailRow extends StatelessWidget {
  const _DetailRow(this.row);

  final LabelledValue row;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Container(
      padding: const EdgeInsets.symmetric(vertical: AioSpace.s8),
      decoration: BoxDecoration(
        border: Border(bottom: BorderSide(color: colours.line)),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AioSpace.s12,
        children: [
          SizedBox(
            width: _labelWidth,
            child: Text(row.label, style: AioType.s13Regular.copyWith(color: colours.muted)),
          ),
          Expanded(
            child: Text(
              row.value,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: AioType.s13Regular.copyWith(color: colours.text),
            ),
          ),
        ],
      ),
    );
  }
}
