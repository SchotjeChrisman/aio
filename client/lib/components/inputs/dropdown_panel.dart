import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';

const _shadowColour = Color(0x1F000000);
const _shadowOffset = Offset(0, 6);
const _shadowBlur = 18.0;

/// The raised panel under a field that lists its choices (a select's options, the
/// recipients' suggestions).
class DropdownPanel extends StatelessWidget {
  const DropdownPanel({super.key, required this.children});

  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Container(
      padding: const EdgeInsets.all(AioSpace.s4),
      decoration: BoxDecoration(
        color: colours.field,
        borderRadius: BorderRadius.circular(AioRadius.s10),
        border: Border.all(color: colours.line),
        boxShadow: const [BoxShadow(color: _shadowColour, offset: _shadowOffset, blurRadius: _shadowBlur)],
      ),
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: children),
    );
  }
}
