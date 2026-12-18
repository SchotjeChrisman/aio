import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _iconSize = 16.0;
const _itemPadding = EdgeInsets.symmetric(horizontal: AioSpace.s10, vertical: AioSpace.s8);
const _shadow = BoxShadow(color: Color(0x1F000000), offset: Offset(0, 6), blurRadius: 18);

/// A pop-up list of actions. Picking one sends `change` with the item's label, which the
/// screen writes to `value`.
class AioMenu extends StatelessWidget {
  const AioMenu(this.props, {super.key, this.onChange});

  final MenuProps props;
  final ValueChanged<String>? onChange;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final onChange = this.onChange;
    return Container(
      padding: const EdgeInsets.all(AioSpace.s4),
      decoration: BoxDecoration(
        color: colours.field,
        borderRadius: BorderRadius.circular(AioRadius.s10),
        border: Border.all(color: colours.line),
        boxShadow: const [_shadow],
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          for (final item in props.items)
            _MenuItemRow(item, onPress: onChange == null ? null : () => onChange(item.label)),
        ],
      ),
    );
  }
}

class _MenuItemRow extends StatelessWidget {
  const _MenuItemRow(this.item, {required this.onPress});

  final MenuItem item;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Pressable(
      onPress: onPress,
      semanticLabel: item.label,
      builder: (context, states) {
        final fill = states.contains(WidgetState.pressed) ? colours.tint : null;
        return FocusRing(
          focused: states.contains(WidgetState.focused),
          radius: AioRadius.s6,
          fill: fill,
          child: Container(
            padding: _itemPadding,
            decoration: BoxDecoration(color: fill, borderRadius: BorderRadius.circular(AioRadius.s6)),
            child: Row(
              spacing: AioSpace.s10,
              children: [
                AioIcon(item.icon, size: _iconSize, colour: colours.muted),
                Expanded(
                  child: Text(
                    item.label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: AioType.s14Regular.copyWith(color: colours.text),
                  ),
                ),
              ],
            ),
          ),
        );
      },
    );
  }
}
