import 'package:flutter/widgets.dart';

/// A field's keyboard focus, for fields that draw it (the accent edge). A
/// [statesController] holding focused lets the gallery show the field focused.
class FieldFocus extends StatefulWidget {
  const FieldFocus({super.key, required this.builder, this.statesController});

  final Widget Function(BuildContext context, FocusNode focusNode, bool focused) builder;
  final WidgetStatesController? statesController;

  @override
  State<FieldFocus> createState() => _FieldFocusState();
}

class _FieldFocusState extends State<FieldFocus> {
  final _focusNode = FocusNode();

  @override
  void initState() {
    super.initState();
    _focusNode.addListener(_rebuild);
    widget.statesController?.addListener(_rebuild);
  }

  @override
  void didUpdateWidget(FieldFocus old) {
    super.didUpdateWidget(old);
    if (old.statesController == widget.statesController) return;
    old.statesController?.removeListener(_rebuild);
    widget.statesController?.addListener(_rebuild);
  }

  @override
  void dispose() {
    widget.statesController?.removeListener(_rebuild);
    _focusNode.dispose();
    super.dispose();
  }

  void _rebuild() => setState(() {});

  @override
  Widget build(BuildContext context) {
    final shownFocused = widget.statesController?.value.contains(WidgetState.focused) ?? false;
    return widget.builder(context, _focusNode, _focusNode.hasFocus || shownFocused);
  }
}
