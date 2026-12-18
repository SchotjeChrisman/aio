import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _spinnerSize = 16.0;
const _turnDuration = Duration(seconds: 1);
const _trackHeight = 4.0;

/// Work under way: a spinner with a label, or with a fraction a bar under the label and its detail.
class AioProgress extends StatelessWidget {
  const AioProgress(this.props, {super.key});

  final ProgressProps props;

  @override
  Widget build(BuildContext context) {
    final fraction = props.fraction;
    if (fraction == null) return _SpinnerProgress(props.label);
    return _BarProgress(label: props.label, detail: props.detail, fraction: fraction.clamp(0.0, 1.0));
  }
}

class _SpinnerProgress extends StatelessWidget {
  const _SpinnerProgress(this.label);

  final String label;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Semantics(
      label: label,
      child: ExcludeSemantics(
        child: Row(
          spacing: AioSpace.s8,
          children: [
            _Spinning(
              child: AioIcon('working', size: _spinnerSize, colour: colours.muted),
            ),
            Flexible(
              child: Text(label, style: AioType.s13Regular.copyWith(color: colours.muted)),
            ),
          ],
        ),
      ),
    );
  }
}

/// Turns its child for as long as it shows, unless the system asks for less motion.
class _Spinning extends StatefulWidget {
  const _Spinning({required this.child});

  final Widget child;

  @override
  State<_Spinning> createState() => _SpinningState();
}

class _SpinningState extends State<_Spinning> with SingleTickerProviderStateMixin {
  late final _turns = AnimationController(vsync: this, duration: _turnDuration);

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final reduceMotion = MediaQuery.maybeDisableAnimationsOf(context) ?? false;
    if (reduceMotion) {
      _turns.stop();
    } else if (!_turns.isAnimating) {
      _turns.repeat();
    }
  }

  @override
  void dispose() {
    _turns.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => RotationTransition(turns: _turns, child: widget.child);
}

class _BarProgress extends StatelessWidget {
  const _BarProgress({required this.label, required this.detail, required this.fraction});

  final String label;
  final String? detail;
  final double fraction;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final detail = this.detail;
    return Semantics(
      label: label,
      value: detail ?? '${(fraction * 100).round()}%',
      child: ExcludeSemantics(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          spacing: AioSpace.s6,
          children: [
            Row(
              spacing: AioSpace.s8,
              children: [
                Expanded(
                  child: Text(
                    label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: AioType.s12SemiBold.copyWith(color: colours.text),
                  ),
                ),
                if (detail != null) Text(detail, style: AioType.s12Regular.copyWith(color: colours.muted)),
              ],
            ),
            _track(colours),
          ],
        ),
      ),
    );
  }

  Widget _track(AioColours colours) {
    final rounded = BorderRadius.circular(AioRadius.s2);
    return Container(
      height: _trackHeight,
      alignment: Alignment.centerLeft,
      decoration: BoxDecoration(color: colours.muted33, borderRadius: rounded),
      child: FractionallySizedBox(
        widthFactor: fraction,
        heightFactor: 1,
        child: DecoratedBox(
          decoration: BoxDecoration(color: colours.accent, borderRadius: rounded),
        ),
      ),
    );
  }
}
