import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';

const homeMarkSide = 32.0;
const homeMarkRadius = AioRadius.s6;
const _iconSize = 16.0;

/// The outlined home square of the phone header and the sidebar's Home row.
class HomeMark extends StatelessWidget {
  const HomeMark({super.key, this.fill, this.hasEdge = true});

  final Color? fill;

  /// False while a focus ring takes the edge's place.
  final bool hasEdge;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Container(
      width: homeMarkSide,
      height: homeMarkSide,
      alignment: Alignment.center,
      decoration: BoxDecoration(
        color: fill,
        borderRadius: BorderRadius.circular(homeMarkRadius),
        border: hasEdge ? Border.all(color: colours.line) : null,
      ),
      child: AioIcon('home', size: _iconSize, colour: colours.muted),
    );
  }
}
