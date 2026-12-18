import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _padding = EdgeInsets.only(left: AioSpace.s2, top: AioSpace.s8, right: AioSpace.s2);
const _underlineHeight = 2.0;
const _underlineRadius = 1.0;

/// A row of tabs over a hairline; the chosen one is underlined.
class AioTabs extends StatelessWidget {
  const AioTabs(this.props, {super.key, this.onChange});

  final TabsProps props;

  /// Gets the tab pressed.
  final ValueChanged<String>? onChange;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Container(
      padding: _padding,
      decoration: BoxDecoration(
        border: Border(bottom: BorderSide(color: colours.line)),
      ),
      child: Row(
        spacing: AioSpace.s20,
        children: [
          for (final tab in props.tabs)
            _Tab(tab, isChosen: tab == props.value, onPress: onChange == null ? null : () => onChange!(tab)),
        ],
      ),
    );
  }
}

class _Tab extends StatelessWidget {
  const _Tab(this.name, {required this.isChosen, this.onPress});

  final String name;
  final bool isChosen;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Semantics(
      selected: isChosen,
      child: Pressable(
        onPress: onPress,
        semanticLabel: name,
        builder: (context, states) => FocusRing(
          focused: states.contains(WidgetState.focused),
          radius: AioRadius.s4,
          child: IntrinsicWidth(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              spacing: AioSpace.s8,
              children: [
                Text(name, style: AioType.s13SemiBold.copyWith(color: isChosen ? colours.text : colours.muted)),
                Container(
                  height: _underlineHeight,
                  decoration: BoxDecoration(
                    color: isChosen ? colours.accent : null,
                    borderRadius: BorderRadius.circular(_underlineRadius),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
