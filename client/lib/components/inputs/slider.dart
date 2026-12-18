import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';

const _trackHeight = 4.0;
const _knobSize = 18.0;
const _knobEdgeWidth = 2.0;

/// Wide enough for "100%", so the track keeps its length as the value changes.
const _percentWidth = 46.0;

/// How far an arrow key moves the value, as a share of the range.
const _keyStep = 0.05;

/// A value in a range, shown as a whole percentage of it. Dragging or tapping the track,
/// or the arrow keys, send `change` with the new value.
class AioSlider extends StatefulWidget {
  const AioSlider(this.props, {super.key, this.onChange});

  final SliderProps props;
  final ValueChanged<double>? onChange;

  @override
  State<AioSlider> createState() => _AioSliderState();
}

class _AioSliderState extends State<AioSlider> {
  bool _focused = false;

  double get _range => widget.props.max - widget.props.min;

  /// Where the value sits in the range, from 0 to 1; an empty range sits at its start.
  double get _fraction => _range <= 0 ? 0 : ((widget.props.value - widget.props.min) / _range).clamp(0, 1);

  void _changeTo(double fraction) {
    widget.onChange?.call(widget.props.min + fraction.clamp(0, 1) * _range);
  }

  void _step(int direction) => _changeTo(_fraction + direction * _keyStep);

  String _percent(double fraction) => '${(fraction * 100).round()}%';

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final fraction = _fraction;
    final canChange = widget.onChange != null;
    return Semantics(
      slider: true,
      value: _percent(fraction),
      increasedValue: _percent((fraction + _keyStep).clamp(0, 1)),
      decreasedValue: _percent((fraction - _keyStep).clamp(0, 1)),
      onIncrease: canChange ? () => _step(1) : null,
      onDecrease: canChange ? () => _step(-1) : null,
      child: FocusableActionDetector(
        enabled: canChange,
        onShowFocusHighlight: (focused) => setState(() => _focused = focused),
        shortcuts: const {
          SingleActivator(LogicalKeyboardKey.arrowRight): _StepIntent(1),
          SingleActivator(LogicalKeyboardKey.arrowUp): _StepIntent(1),
          SingleActivator(LogicalKeyboardKey.arrowLeft): _StepIntent(-1),
          SingleActivator(LogicalKeyboardKey.arrowDown): _StepIntent(-1),
        },
        actions: {_StepIntent: CallbackAction<_StepIntent>(onInvoke: (intent) => _step(intent.direction))},
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: AioSpace.s8),
          child: Row(
            spacing: AioSpace.s14,
            children: [
              Expanded(child: Builder(builder: (context) => _track(context, colours))),
              SizedBox(
                width: _percentWidth,
                child: Text(_percent(fraction), style: AioType.s13SemiBold.copyWith(color: colours.muted)),
              ),
            ],
          ),
        ),
      ),
    );
  }

  /// [context] is the track's own, whose width turns a touch into a fraction.
  Widget _track(BuildContext context, AioColours colours) {
    void changeAt(Offset position) => _changeTo(position.dx / context.size!.width);
    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      onTapDown: (details) => changeAt(details.localPosition),
      onHorizontalDragUpdate: (details) => changeAt(details.localPosition),
      child: SizedBox(
        height: _knobSize,
        child: Stack(
          clipBehavior: Clip.none,
          alignment: Alignment.centerLeft,
          children: [
            _bar(colours.muted33),
            FractionallySizedBox(
              widthFactor: _fraction,
              heightFactor: 1,
              alignment: Alignment.centerLeft,
              child: Stack(
                clipBehavior: Clip.none,
                alignment: Alignment.centerLeft,
                children: [
                  _bar(colours.accent),
                  Positioned(right: -_knobSize / 2, child: _knob(colours)),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _knob(AioColours colours) => FocusRing(
    focused: _focused,
    radius: _knobSize / 2,
    child: Container(
      width: _knobSize,
      height: _knobSize,
      decoration: BoxDecoration(
        color: colours.field,
        shape: BoxShape.circle,
        border: Border.all(color: colours.accent, width: _knobEdgeWidth),
      ),
    ),
  );

  Widget _bar(Color colour) => Container(
    width: double.infinity,
    height: _trackHeight,
    decoration: BoxDecoration(color: colour, borderRadius: BorderRadius.circular(_trackHeight / 2)),
  );
}

class _StepIntent extends Intent {
  const _StepIntent(this.direction);

  final int direction;
}
