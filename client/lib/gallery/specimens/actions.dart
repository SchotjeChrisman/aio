import 'package:flutter/widgets.dart';

import '../../components/actions/ask_button.dart';
import '../../components/actions/button.dart';
import '../../components/actions/icon_button.dart';
import '../../components/actions/text_action.dart';
import '../../protocol/catalog.g.dart';
import '../specimen.dart';

const _buttonLabels = {
  ButtonKind.PRIMARY: ('Send', null),
  ButtonKind.DESTRUCTIVE: ('Delete', null),
  ButtonKind.SECONDARY: ('Reply', 'reply'),
  ButtonKind.QUIET: ('Reply', 'reply'),
};

/// The interaction states the gallery shows beside the default one.
const shownStates = {'Pressed': WidgetState.pressed, 'Focused': WidgetState.focused};

final actionsSpecimens = [
  Specimen('Button', [
    for (final kind in [ButtonKind.PRIMARY, ButtonKind.DESTRUCTIVE, ButtonKind.SECONDARY, ButtonKind.QUIET]) ...[
      Variant('${kind.name}, Default', (_) => AioButton(_button(kind))),
      for (final MapEntry(key: name, value: state) in shownStates.entries)
        Variant(
          '${kind.name}, $name',
          (_) => AioButton(_button(kind), statesController: WidgetStatesController({state})),
        ),
      Variant('${kind.name}, Disabled', (_) => AioButton(_button(kind, disabled: true))),
    ],
  ]),
  Specimen('Icon button', [
    for (final kind in [IconButtonKind.OUTLINED, IconButtonKind.PLAIN]) ...[
      Variant('${kind.name}, Default', (_) => AioIconButton(_iconButton(kind))),
      for (final MapEntry(key: name, value: state) in shownStates.entries)
        Variant(
          '${kind.name}, $name',
          (_) => AioIconButton(_iconButton(kind), statesController: WidgetStatesController({state})),
        ),
      Variant('${kind.name}, Disabled', (_) => AioIconButton(_iconButton(kind, disabled: true))),
    ],
  ]),
  Specimen('Text action', [
    for (final tone in [TextActionTone.MUTED, TextActionTone.ACCENT])
      Variant(tone.name, (_) => AioTextAction(TextActionProps(label: 'Edit', tone: tone))),
  ]),
  Specimen('Ask button', [
    Variant('Default', (_) => const AioAskButton()),
    Variant('Pressed', (_) => AioAskButton(statesController: WidgetStatesController({WidgetState.pressed}))),
  ]),
];

IconButtonProps _iconButton(IconButtonKind kind, {bool disabled = false}) =>
    IconButtonProps(kind: kind, icon: 'archive', label: 'Archive', disabled: disabled);

ButtonProps _button(ButtonKind kind, {bool disabled = false}) {
  final (label, icon) = _buttonLabels[kind]!;
  return ButtonProps(kind: kind, label: label, icon: icon, disabled: disabled);
}
