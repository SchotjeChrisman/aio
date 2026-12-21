import 'package:flutter/widgets.dart';

import '../../design/theme.dart';

/// The editable text inside every field: shows [placeholder] while empty, follows [value]
/// as the screen's state changes it, and reports what the user types through [onChange].
class FieldText extends StatefulWidget {
  const FieldText({
    super.key,
    required this.value,
    required this.style,
    this.placeholder,
    this.placeholderStyle,
    this.maxLines = 1,
    this.enabled = true,
    this.isSecret = false,
    this.focusNode,
    this.semanticLabel,
    this.onChange,
    this.onSubmit,
  });

  final String value;
  final TextStyle style;
  final String? placeholder;

  /// Defaults to [style] in the muted colour.
  final TextStyle? placeholderStyle;
  final int maxLines;
  final bool enabled;

  /// Shows dots for what is typed and keeps it off the clipboard.
  final bool isSecret;
  final FocusNode? focusNode;
  final String? semanticLabel;
  final ValueChanged<String>? onChange;
  final VoidCallback? onSubmit;

  @override
  State<FieldText> createState() => _FieldTextState();
}

class _FieldTextState extends State<FieldText> {
  late final _controller = TextEditingController(text: widget.value);
  FocusNode? _ownFocusNode;

  FocusNode get _focusNode => widget.focusNode ?? (_ownFocusNode ??= FocusNode());

  @override
  void didUpdateWidget(FieldText old) {
    super.didUpdateWidget(old);
    // Only a value that differs from the typed text is written back: rewriting the same
    // text would move the caret while the user types.
    if (widget.value != _controller.text) {
      _controller.value = TextEditingValue(
        text: widget.value,
        selection: TextSelection.collapsed(offset: widget.value.length),
      );
    }
  }

  @override
  void dispose() {
    _controller.dispose();
    _ownFocusNode?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final placeholder = widget.placeholder;
    final onSubmit = widget.onSubmit;
    return Stack(
      children: [
        if (placeholder != null)
          ValueListenableBuilder(
            valueListenable: _controller,
            builder: (context, typed, _) => typed.text.isNotEmpty
                ? const SizedBox.shrink()
                : ExcludeSemantics(
                    child: Text(
                      placeholder,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: widget.placeholderStyle ?? widget.style.copyWith(color: colours.muted),
                    ),
                  ),
          ),
        Semantics(
          label: widget.semanticLabel ?? placeholder,
          child: IgnorePointer(
            ignoring: !widget.enabled,
            child: ExcludeFocus(
              excluding: !widget.enabled,
              child: EditableText(
                controller: _controller,
                focusNode: _focusNode,
                readOnly: !widget.enabled,
                obscureText: widget.isSecret,
                style: widget.style,
                maxLines: widget.maxLines,
                minLines: 1,
                cursorColor: colours.text,
                backgroundCursorColor: colours.muted,
                selectionColor: colours.muted33,
                onChanged: widget.onChange,
                onSubmitted: onSubmit == null ? null : (_) => onSubmit(),
              ),
            ),
          ),
        ),
      ],
    );
  }
}
