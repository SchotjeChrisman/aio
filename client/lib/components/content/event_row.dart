import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _timeWidth = 44.0;
const _barWidth = 3.0;
const _barHeight = 34.0;
const _lineGap = 1.0;

/// An event of a day: its time, a bar that is solid while busy and muted while free, its
/// title and place.
class AioEventRow extends StatelessWidget {
  const AioEventRow(this.props, {super.key});

  final EventRowProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final free = props.free ?? false;
    final place = props.place;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: AioSpace.s6),
      child: Row(
        spacing: AioSpace.s10,
        children: [
          SizedBox(
            width: _timeWidth,
            child: Text(props.time, style: AioType.s13SemiBold.copyWith(color: colours.text)),
          ),
          Container(
            width: _barWidth,
            height: _barHeight,
            decoration: BoxDecoration(
              color: free ? colours.muted : colours.accent,
              borderRadius: BorderRadius.circular(AioRadius.s2),
            ),
          ),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              spacing: _lineGap,
              children: [
                Text(
                  props.title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: AioType.s14SemiBold.copyWith(color: colours.text),
                ),
                if (place != null)
                  Text(
                    place,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: AioType.s12Regular.copyWith(color: colours.muted),
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
