import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';
import 'field_text.dart';

const _ringWidth = 1.5;
const _iconSize = 16.0;

/// The agent's field, in its gold, maroon and navy ring. Typed, its arrow sends `submit`;
/// while the agent answers ([AskFieldProps.busy]) it is read only and offers `stop`.
class AioAskField extends StatelessWidget {
  const AioAskField(this.props, {super.key, this.onChange, this.onSubmit, this.onStop});

  final AskFieldProps props;
  final ValueChanged<String>? onChange;
  final VoidCallback? onSubmit;
  final VoidCallback? onStop;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final busy = props.busy ?? false;
    return Container(
      padding: const EdgeInsets.all(_ringWidth),
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(AioRadius.s8 + _ringWidth),
        gradient: LinearGradient(
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
          colors: [colours.agentGold, colours.agentMaroon, colours.agentNavy],
          transform: const _UnitSquareDiagonal(),
        ),
      ),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: AioSpace.s14, vertical: AioSpace.s12),
        decoration: BoxDecoration(color: colours.field, borderRadius: BorderRadius.circular(AioRadius.s8)),
        child: Row(
          spacing: AioSpace.s8,
          children: [
            Expanded(
              child: FieldText(
                value: props.value,
                placeholder: props.placeholder,
                enabled: !busy,
                style: AioType.s14Regular.copyWith(color: busy ? colours.muted : colours.text),
                onChange: onChange,
                onSubmit: onSubmit,
              ),
            ),
            if (busy)
              _IconAction(icon: 'stop', label: 'Stop', onPress: onStop)
            else if (props.value.isNotEmpty)
              _IconAction(icon: 'send', label: 'Send', onPress: onSubmit),
          ],
        ),
      ),
    );
  }
}

class _IconAction extends StatelessWidget {
  const _IconAction({required this.icon, required this.label, this.onPress});

  final String icon;
  final String label;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Pressable(
      onPress: onPress,
      semanticLabel: label,
      builder: (context, states) => FocusRing(
        focused: states.contains(WidgetState.focused),
        radius: AioRadius.s4,
        child: AioIcon(icon, size: _iconSize, colour: colours.text),
      ),
    );
  }
}

/// The design lays a gradient out in the box's unit square, so a corner to corner
/// gradient keeps its middle on the other diagonal however wide the box is; Flutter lays
/// it out in pixels, where the middle runs square to the long diagonal. This skews
/// Flutter's gradient onto the design's, keeping its two ends in their corners.
class _UnitSquareDiagonal extends GradientTransform {
  const _UnitSquareDiagonal();

  @override
  Matrix4 transform(Rect bounds, {TextDirection? textDirection}) {
    final width = bounds.width;
    final height = bounds.height;
    final squaredDiagonal = width * width + height * height;
    final skew = Matrix4.identity()
      ..setEntry(0, 0, (width * width + width * height) / squaredDiagonal)
      ..setEntry(0, 1, (width * height - width * width) / squaredDiagonal)
      ..setEntry(1, 0, (width * height - height * height) / squaredDiagonal)
      ..setEntry(1, 1, (height * height + width * height) / squaredDiagonal);
    return Matrix4.translationValues(bounds.left, bounds.top, 0)
      ..multiply(skew)
      ..multiply(Matrix4.translationValues(-bounds.left, -bounds.top, 0));
  }
}
