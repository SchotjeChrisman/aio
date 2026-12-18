import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../actions/button.dart';
import '../focus_ring.dart';
import '../pressable.dart';
import 'field_text.dart';

const _padding = EdgeInsets.fromLTRB(AioSpace.s14, AioSpace.s12, AioSpace.s10, AioSpace.s8);
const _maxLines = 3;
const _toolSize = 32.0;
const _toolIconSize = 18.0;

/// A reply being written, with reply all, forward and attach beside its send button,
/// which sends `submit`.
class AioComposer extends StatelessWidget {
  const AioComposer(
    this.props, {
    super.key,
    this.onChange,
    this.onSubmit,
    this.onReplyAll,
    this.onForward,
    this.onAttach,
  });

  final ComposerProps props;
  final ValueChanged<String>? onChange;
  final VoidCallback? onSubmit;
  final VoidCallback? onReplyAll;
  final VoidCallback? onForward;
  final VoidCallback? onAttach;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    // Written text runs at paragraph height; the empty field keeps the placeholder's
    // single line height, as in the design.
    final style = props.value.isEmpty ? AioType.s14Regular : AioType.s14RegularParagraph;
    return Container(
      padding: _padding,
      decoration: BoxDecoration(
        color: colours.surface,
        borderRadius: BorderRadius.circular(AioRadius.s10),
        border: Border.all(color: colours.muted),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: AioSpace.s10,
        children: [
          FieldText(
            value: props.value,
            placeholder: props.placeholder,
            placeholderStyle: AioType.s14Regular.copyWith(color: colours.muted),
            maxLines: _maxLines,
            style: style.copyWith(color: colours.text),
            onChange: onChange,
          ),
          Row(
            spacing: AioSpace.s2,
            children: [
              _Tool(icon: 'reply-all', label: 'Reply all', onPress: onReplyAll),
              _Tool(icon: 'forward', label: 'Forward', onPress: onForward),
              _Tool(icon: 'attachment', label: 'Attach', onPress: onAttach),
              const Spacer(),
              AioButton(
                ButtonProps(kind: ButtonKind.PRIMARY, label: props.sendLabel),
                onPress: onSubmit,
              ),
            ],
          ),
        ],
      ),
    );
  }
}

class _Tool extends StatelessWidget {
  const _Tool({required this.icon, required this.label, this.onPress});

  final String icon;
  final String label;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Pressable(
      onPress: onPress,
      semanticLabel: label,
      builder: (context, states) {
        final pressed = states.contains(WidgetState.pressed);
        return FocusRing(
          focused: states.contains(WidgetState.focused),
          radius: AioRadius.s8,
          child: Container(
            width: _toolSize,
            height: _toolSize,
            alignment: Alignment.center,
            decoration: BoxDecoration(
              color: pressed ? colours.tint : null,
              borderRadius: BorderRadius.circular(AioRadius.s8),
            ),
            child: AioIcon(icon, size: _toolIconSize, colour: colours.muted),
          ),
        );
      },
    );
  }
}
