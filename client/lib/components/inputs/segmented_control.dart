import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _inset = 3.0;

/// One choice out of a few, side by side; pressing one sends `change` with it.
class AioSegmentedControl extends StatelessWidget {
  const AioSegmentedControl(this.props, {super.key, this.onChange});

  final SegmentedControlProps props;
  final ValueChanged<String>? onChange;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final onChange = this.onChange;
    return Container(
      padding: const EdgeInsets.all(_inset),
      decoration: BoxDecoration(
        color: colours.surface,
        borderRadius: BorderRadius.circular(AioRadius.s8),
        border: Border.all(color: colours.line),
      ),
      child: Row(
        spacing: AioSpace.s2,
        children: [
          for (final option in props.options)
            Expanded(
              child: _Segment(
                option,
                chosen: option == props.value,
                onPress: onChange == null ? null : () => onChange(option),
              ),
            ),
        ],
      ),
    );
  }
}

class _Segment extends StatelessWidget {
  const _Segment(this.option, {required this.chosen, this.onPress});

  final String option;
  final bool chosen;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Semantics(
      selected: chosen,
      inMutuallyExclusiveGroup: true,
      child: Pressable(
        onPress: onPress,
        builder: (context, states) => FocusRing(
          focused: states.contains(WidgetState.focused),
          radius: AioRadius.s6,
          child: Container(
            padding: const EdgeInsets.symmetric(vertical: AioSpace.s6),
            alignment: Alignment.center,
            decoration: BoxDecoration(
              color: chosen ? colours.field : null,
              borderRadius: BorderRadius.circular(AioRadius.s6),
            ),
            child: Text(
              option,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: AioType.s13SemiBold.copyWith(color: chosen ? colours.text : colours.muted),
            ),
          ),
        ),
      ),
    );
  }
}
