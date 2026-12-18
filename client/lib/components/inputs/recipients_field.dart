import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../basics/avatar.dart';
import '../pressable.dart';
import 'dropdown_panel.dart';
import 'field_box.dart';
import 'field_focus.dart';
import 'field_text.dart';

const _verticalPadding = 7.0;
const _chipAvatarDiameter = 20.0;
const _suggestionAvatarDiameter = 24.0;
const _suggestionVerticalPadding = 6.0;

/// The narrowest the typing space gets before it moves to a line of its own.
const _typingMinWidth = 48.0;

/// Chosen people as chips, then what the user types, with the suggestions for it below.
/// Picking one (or Enter, which picks the first) sends `pick` with that person.
class AioRecipientsField extends StatelessWidget {
  const AioRecipientsField(this.props, {super.key, this.onChange, this.onPick, this.statesController});

  final RecipientsFieldProps props;
  final ValueChanged<String>? onChange;
  final ValueChanged<Person>? onPick;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final suggestions = props.suggestions ?? const [];
    final onPick = this.onPick;
    return FieldFocus(
      statesController: statesController,
      builder: (context, focusNode, focused) => Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: AioSpace.s4,
        children: [
          GestureDetector(
            onTap: focusNode.requestFocus,
            child: FieldBox(
              active: focused,
              padding: const EdgeInsets.symmetric(horizontal: AioSpace.s12, vertical: _verticalPadding),
              child: Wrap(
                spacing: AioSpace.s6,
                runSpacing: AioSpace.s6,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  Text(props.label, style: AioType.s13SemiBold.copyWith(color: colours.muted)),
                  for (final person in props.recipients) _RecipientChip(person),
                  IntrinsicWidth(
                    child: ConstrainedBox(
                      constraints: const BoxConstraints(minWidth: _typingMinWidth),
                      child: FieldText(
                        value: props.value,
                        focusNode: focusNode,
                        semanticLabel: props.label,
                        style: AioType.s14Regular.copyWith(color: colours.text),
                        onChange: onChange,
                        onSubmit: onPick == null || suggestions.isEmpty ? null : () => onPick(suggestions.first),
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
          if (suggestions.isNotEmpty)
            DropdownPanel(
              children: [
                for (final (index, person) in suggestions.indexed)
                  _SuggestionRow(
                    person,
                    picksOnEnter: index == 0,
                    onPress: onPick == null ? null : () => onPick(person),
                  ),
              ],
            ),
        ],
      ),
    );
  }
}

class _RecipientChip extends StatelessWidget {
  const _RecipientChip(this.person);

  final Person person;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Container(
      padding: const EdgeInsets.fromLTRB(AioSpace.s2, AioSpace.s2, AioSpace.s8, AioSpace.s2),
      decoration: BoxDecoration(color: colours.tint, borderRadius: BorderRadius.circular(AioRadius.s12)),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        spacing: AioSpace.s6,
        children: [
          ExcludeSemantics(
            child: AioAvatar(name: person.name, diameter: _chipAvatarDiameter, style: AioType.s7SemiBold),
          ),
          Text(person.name, style: AioType.s13SemiBold.copyWith(color: colours.text)),
        ],
      ),
    );
  }
}

class _SuggestionRow extends StatelessWidget {
  const _SuggestionRow(this.person, {required this.picksOnEnter, this.onPress});

  final Person person;

  /// The row Enter picks is tinted, so the user knows which one it takes.
  final bool picksOnEnter;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final address = person.address;
    return Pressable(
      onPress: onPress,
      builder: (context, states) {
        final tinted = picksOnEnter || states.contains(WidgetState.pressed) || states.contains(WidgetState.focused);
        return Container(
          padding: const EdgeInsets.symmetric(horizontal: AioSpace.s10, vertical: _suggestionVerticalPadding),
          decoration: BoxDecoration(
            color: tinted ? colours.tint : null,
            borderRadius: BorderRadius.circular(AioRadius.s8),
          ),
          child: Row(
            spacing: AioSpace.s8,
            children: [
              ExcludeSemantics(
                child: AioAvatar(name: person.name, diameter: _suggestionAvatarDiameter, style: AioType.s9SemiBold),
              ),
              Expanded(
                child: Text(
                  person.name,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: AioType.s13SemiBold.copyWith(color: colours.text),
                ),
              ),
              if (address != null) Text(address, style: AioType.s12Regular.copyWith(color: colours.muted)),
            ],
          ),
        );
      },
    );
  }
}
