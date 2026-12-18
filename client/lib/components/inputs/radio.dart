import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _circleSize = 18.0;
const _edgeWidth = 1.5;
const _pointSize = 8.0;

/// One choice of a group: on while the group's value is this radio's option; pressing
/// it sends `change` with that option.
class AioRadio extends StatelessWidget {
  const AioRadio(this.props, {super.key, this.onChange});

  final RadioProps props;
  final ValueChanged<String>? onChange;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final on = props.value == props.option;
    final onChange = this.onChange;
    return Semantics(
      checked: on,
      inMutuallyExclusiveGroup: true,
      child: Pressable(
        isButton: false,
        onPress: onChange == null ? null : () => onChange(props.option),
        builder: (context, states) => Row(
          mainAxisSize: MainAxisSize.min,
          spacing: AioSpace.s10,
          children: [
            FocusRing(
              focused: states.contains(WidgetState.focused),
              radius: _circleSize / 2,
              child: Container(
                width: _circleSize,
                height: _circleSize,
                alignment: Alignment.center,
                decoration: BoxDecoration(
                  color: colours.surface,
                  shape: BoxShape.circle,
                  border: Border.all(color: on ? colours.accent : colours.muted, width: _edgeWidth),
                ),
                child: on
                    ? Container(
                        width: _pointSize,
                        height: _pointSize,
                        decoration: BoxDecoration(color: colours.accent, shape: BoxShape.circle),
                      )
                    : null,
              ),
            ),
            Text(props.label, style: AioType.s14Regular.copyWith(color: colours.text)),
          ],
        ),
      ),
    );
  }
}
