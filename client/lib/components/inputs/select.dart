import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';
import 'dropdown_panel.dart';
import 'field_box.dart';

const _expandIconSize = 16.0;
const _chosenIconSize = 14.0;

/// Pressing it opens its options below it; picking one sends `change` with it and closes.
class AioSelect extends StatefulWidget {
  const AioSelect(this.props, {super.key, this.onChange, this.initiallyOpen = false});

  final SelectProps props;
  final ValueChanged<String>? onChange;
  final bool initiallyOpen;

  @override
  State<AioSelect> createState() => _AioSelectState();
}

class _AioSelectState extends State<AioSelect> {
  late bool _open = widget.initiallyOpen;

  void _toggle() => setState(() => _open = !_open);

  void _pick(String option) {
    setState(() => _open = false);
    widget.onChange?.call(option);
  }

  @override
  Widget build(BuildContext context) {
    final props = widget.props;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AioSpace.s4,
      children: [
        Semantics(
          expanded: _open,
          child: Pressable(onPress: _toggle, builder: (context, states) => _box(context, states)),
        ),
        if (_open)
          DropdownPanel(
            children: [
              for (final option in props.options)
                _Option(option, chosen: option == props.value, onPress: () => _pick(option)),
            ],
          ),
      ],
    );
  }

  Widget _box(BuildContext context, Set<WidgetState> states) {
    final colours = AioTheme.of(context);
    return FocusRing(
      focused: states.contains(WidgetState.focused) && !_open,
      radius: AioRadius.s8,
      child: FieldBox(
        active: _open,
        padding: const EdgeInsets.symmetric(horizontal: AioSpace.s12, vertical: AioSpace.s10),
        child: Row(
          spacing: AioSpace.s8,
          children: [
            Expanded(
              child: Text(
                widget.props.value,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: AioType.s14Regular.copyWith(color: colours.text),
              ),
            ),
            AioIcon('expand', size: _expandIconSize, colour: colours.muted),
          ],
        ),
      ),
    );
  }
}

class _Option extends StatelessWidget {
  const _Option(this.option, {required this.chosen, required this.onPress});

  final String option;
  final bool chosen;
  final VoidCallback onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Semantics(
      selected: chosen,
      child: Pressable(
        onPress: onPress,
        builder: (context, states) {
          final tinted = states.contains(WidgetState.pressed) || states.contains(WidgetState.focused);
          return Container(
            padding: const EdgeInsets.symmetric(horizontal: AioSpace.s10, vertical: AioSpace.s8),
            decoration: BoxDecoration(
              color: tinted ? colours.tint : null,
              borderRadius: BorderRadius.circular(AioRadius.s6),
            ),
            child: Row(
              spacing: AioSpace.s10,
              children: [
                Expanded(
                  child: Text(
                    option,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: AioType.s14Regular.copyWith(color: colours.text),
                  ),
                ),
                if (chosen) AioIcon('done', size: _chosenIconSize, colour: colours.text),
              ],
            ),
          );
        },
      ),
    );
  }
}
