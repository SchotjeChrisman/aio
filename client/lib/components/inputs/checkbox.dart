import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _boxSize = 18.0;
const _edgeWidth = 1.5;
const _tickSize = 12.0;

/// Pressing it sends `change` with the opposite value.
class AioCheckbox extends StatelessWidget {
  const AioCheckbox(this.props, {super.key, this.onChange});

  final CheckboxProps props;
  final ValueChanged<bool>? onChange;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final onChange = this.onChange;
    return Semantics(
      checked: props.value,
      child: Pressable(
        isButton: false,
        onPress: onChange == null ? null : () => onChange(!props.value),
        builder: (context, states) => Row(
          mainAxisSize: MainAxisSize.min,
          spacing: AioSpace.s10,
          children: [
            FocusRing(
              focused: states.contains(WidgetState.focused),
              radius: AioRadius.s4,
              child: Container(
                width: _boxSize,
                height: _boxSize,
                alignment: Alignment.center,
                decoration: BoxDecoration(
                  color: props.value ? colours.accent : colours.surface,
                  borderRadius: BorderRadius.circular(AioRadius.s4),
                  border: props.value ? null : Border.all(color: colours.muted, width: _edgeWidth),
                ),
                child: props.value ? AioIcon('done', size: _tickSize, colour: colours.onAccent) : null,
              ),
            ),
            Text(props.label, style: AioType.s14Regular.copyWith(color: colours.text)),
          ],
        ),
      ),
    );
  }
}
