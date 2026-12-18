import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _trackWidth = 36.0;
const _trackHeight = 20.0;
const _knobSize = 16.0;

/// A labelled on/off row; pressing it sends `change` with the opposite value.
class AioSwitch extends StatelessWidget {
  const AioSwitch(this.props, {super.key, this.onChange});

  final SwitchProps props;
  final ValueChanged<bool>? onChange;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final on = props.value;
    final onChange = this.onChange;
    return Semantics(
      toggled: on,
      child: Pressable(
        isButton: false,
        onPress: onChange == null ? null : () => onChange(!on),
        builder: (context, states) => Row(
          spacing: AioSpace.s12,
          children: [
            Expanded(
              child: Text(
                props.label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: AioType.s14Regular.copyWith(color: colours.text),
              ),
            ),
            FocusRing(
              focused: states.contains(WidgetState.focused),
              radius: _trackHeight / 2,
              child: Container(
                width: _trackWidth,
                height: _trackHeight,
                padding: const EdgeInsets.all(AioSpace.s2),
                alignment: on ? Alignment.centerRight : Alignment.centerLeft,
                decoration: BoxDecoration(
                  color: on ? colours.accent : colours.muted33,
                  borderRadius: BorderRadius.circular(_trackHeight / 2),
                ),
                child: Container(
                  width: _knobSize,
                  height: _knobSize,
                  decoration: BoxDecoration(color: on ? colours.onAccent : colours.field, shape: BoxShape.circle),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
