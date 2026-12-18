import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../protocol/catalog.g.dart';

const _diameter = 8.0;

class AioStateDot extends StatelessWidget {
  const AioStateDot(this.state, {super.key});

  final Badge state;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Container(
      width: _diameter,
      height: _diameter,
      decoration: BoxDecoration(color: state == Badge.NEW ? colours.newColour : colours.due, shape: BoxShape.circle),
    );
  }
}
