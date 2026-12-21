import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import 'field_box.dart';
import 'field_focus.dart';
import 'field_text.dart';

const _errorIconSize = 12.0;
const _hintMaxLines = 2;

/// A labelled field; `help` shows under it, and `error`, with its icon, in its place.
class AioTextField extends StatelessWidget {
  const AioTextField(
    this.props, {
    super.key,
    this.isSecret = false,
    this.onChange,
    this.onSubmit,
    this.statesController,
  });

  final TextFieldProps props;

  /// Hides what is typed: the client's own passphrase prompt, or a screen's `secret` field.
  final bool isSecret;
  final ValueChanged<String>? onChange;
  final VoidCallback? onSubmit;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final disabled = props.disabled ?? false;
    return FieldFocus(
      statesController: statesController,
      builder: (context, focusNode, focused) => Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: AioSpace.s6,
        children: [
          Text(props.label, style: AioType.s12SemiBold.copyWith(color: colours.muted)),
          FieldBox(
            active: focused && !disabled,
            filled: !disabled,
            padding: const EdgeInsets.symmetric(horizontal: AioSpace.s12, vertical: AioSpace.s10),
            child: FieldText(
              value: props.value,
              placeholder: props.placeholder,
              enabled: !disabled,
              isSecret: isSecret,
              focusNode: focusNode,
              semanticLabel: props.label,
              style: AioType.s14Regular.copyWith(color: disabled ? colours.muted : colours.text),
              onChange: onChange,
              onSubmit: onSubmit,
            ),
          ),
          ?_hint(colours),
        ],
      ),
    );
  }

  Widget? _hint(AioColours colours) {
    final error = props.error;
    if (error != null) {
      return Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AioSpace.s6,
        children: [
          AioIcon('error', size: _errorIconSize, colour: colours.text),
          Expanded(child: _hintText(error, colours.text)),
        ],
      );
    }
    final help = props.help;
    return help == null ? null : _hintText(help, colours.muted);
  }

  Widget _hintText(String text, Color colour) => Text(
    text,
    maxLines: _hintMaxLines,
    overflow: TextOverflow.ellipsis,
    style: AioType.s12Regular.copyWith(color: colour),
  );
}
