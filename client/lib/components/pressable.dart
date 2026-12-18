import 'package:flutter/widgets.dart';

/// What every pressable component shares: tap, Enter and Space, keyboard focus and, unless
/// [isButton] is false, the screen reader's button role. [builder] draws the component in its current states;
/// a [statesController] lets the gallery show a state without pressing.
class Pressable extends StatefulWidget {
  const Pressable({
    super.key,
    required this.builder,
    this.onPress,
    this.disabled = false,
    this.semanticLabel,
    this.statesController,
    this.isButton = true,
  });

  final Widget Function(BuildContext context, Set<WidgetState> states) builder;
  final VoidCallback? onPress;
  final bool disabled;
  final String? semanticLabel;
  final WidgetStatesController? statesController;

  /// False for toggles, which a screen reader announces as checked or on instead.
  final bool isButton;

  @override
  State<Pressable> createState() => _PressableState();
}

class _PressableState extends State<Pressable> {
  late WidgetStatesController _states = widget.statesController ?? WidgetStatesController();

  @override
  void initState() {
    super.initState();
    _states.addListener(_rebuild);
    _states.update(WidgetState.disabled, widget.disabled);
  }

  @override
  void didUpdateWidget(Pressable old) {
    super.didUpdateWidget(old);
    if (old.statesController != widget.statesController) {
      _states.removeListener(_rebuild);
      if (old.statesController == null) _states.dispose();
      _states = widget.statesController ?? WidgetStatesController();
      _states.addListener(_rebuild);
    }
    _states.update(WidgetState.disabled, widget.disabled);
  }

  @override
  void dispose() {
    _states.removeListener(_rebuild);
    if (widget.statesController == null) _states.dispose();
    super.dispose();
  }

  void _rebuild() => setState(() {});

  bool get _canPress => !widget.disabled && widget.onPress != null;

  void _press() {
    if (_canPress) widget.onPress!();
  }

  void _setPressed(bool pressed) => _states.update(WidgetState.pressed, pressed && _canPress);

  @override
  Widget build(BuildContext context) {
    return Semantics(
      button: widget.isButton,
      enabled: !widget.disabled,
      label: widget.semanticLabel,
      onTap: _canPress ? _press : null,
      child: FocusableActionDetector(
        enabled: !widget.disabled,
        mouseCursor: _canPress ? SystemMouseCursors.click : MouseCursor.defer,
        onShowFocusHighlight: (focused) => _states.update(WidgetState.focused, focused),
        actions: {ActivateIntent: CallbackAction<ActivateIntent>(onInvoke: (_) => _press())},
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTapDown: (_) => _setPressed(true),
          onTapUp: (_) => _setPressed(false),
          onTapCancel: () => _setPressed(false),
          onTap: _press,
          child: widget.builder(context, _states.value),
        ),
      ),
    );
  }
}
