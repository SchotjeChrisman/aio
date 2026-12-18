import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';

const _padding = EdgeInsets.only(top: 9, bottom: 13);
const _gripWidth = 36.0;
const _gripHeight = 4.0;

/// The top edge of the phone's app drawer, with the grip that shows it can be dragged.
class AioDrawerEdge extends StatelessWidget {
  const AioDrawerEdge({super.key});

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Container(
      padding: _padding,
      alignment: Alignment.topCenter,
      decoration: BoxDecoration(
        color: colours.raised,
        border: Border.all(color: colours.line),
        borderRadius: const BorderRadius.vertical(top: Radius.circular(AioRadius.s14)),
      ),
      child: Container(
        width: _gripWidth,
        height: _gripHeight,
        decoration: BoxDecoration(color: colours.muted, borderRadius: BorderRadius.circular(AioRadius.s2)),
      ),
    );
  }
}
