import 'package:flutter/widgets.dart';

import '../../components/inputs/ask_field.dart';
import '../../components/inputs/checkbox.dart';
import '../../components/inputs/composer.dart';
import '../../components/inputs/date_and_time_field.dart';
import '../../components/inputs/month.dart';
import '../../components/inputs/radio.dart';
import '../../components/inputs/recipients_field.dart';
import '../../components/inputs/search_field.dart';
import '../../components/inputs/segmented_control.dart';
import '../../components/inputs/select.dart';
import '../../components/inputs/slider.dart';
import '../../components/inputs/switch.dart';
import '../../components/inputs/text_field.dart';
import '../../protocol/catalog.g.dart';
import '../specimen.dart';

const _subjectHelp = 'Shown to everyone you write to';
const _replyPlaceholder = 'Reply to Mara, Tom and Jonas';
const _frequencies = ['Never', 'Every day', 'Every week', 'Every month'];
const _calendarViews = ['Day', 'Week', 'Month'];

final _recipients = [Person(name: 'Mara Lind'), Person(name: 'Tom Becker')];

final inputsSpecimens = [
  Specimen(variantWidth: phoneRowWidth, 'Ask field', [
    Variant('Empty', (_) => AioAskField(AskFieldProps(placeholder: 'Ask or search', value: ''))),
    Variant(
      'Typed',
      (_) => AioAskField(AskFieldProps(placeholder: 'Ask or search', value: 'Am I free on Friday evening?')),
    ),
    Variant(
      'Busy',
      (_) => AioAskField(AskFieldProps(placeholder: 'Looking through Calendar and Mail', value: '', busy: true)),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Search field', [
    Variant('Empty', (_) => AioSearchField(SearchFieldProps(placeholder: 'Search apps', value: ''))),
    Variant('Typed', (_) => AioSearchField(SearchFieldProps(placeholder: 'Search apps', value: 'ca'))),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Text field', [
    Variant(
      'Empty',
      (_) => AioTextField(TextFieldProps(label: 'Label', placeholder: 'Subject', value: '', help: _subjectHelp)),
    ),
    Variant(
      'Filled',
      (_) => AioTextField(TextFieldProps(label: 'Label', value: 'Dinner on Friday?', help: _subjectHelp)),
    ),
    Variant(
      'Focused',
      (_) => AioTextField(
        TextFieldProps(label: 'Label', value: 'Dinner on Friday?', help: _subjectHelp),
        statesController: WidgetStatesController({WidgetState.focused}),
      ),
    ),
    Variant(
      'Error',
      (_) => AioTextField(
        TextFieldProps(
          label: 'Label',
          value: 'mara@lind',
          help: _subjectHelp,
          error: 'Not a full address: it needs a domain, such as lind.example',
        ),
      ),
    ),
    Variant(
      'Disabled',
      (_) =>
          AioTextField(TextFieldProps(label: 'Label', value: 'Dinner on Friday?', help: _subjectHelp, disabled: true)),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Recipients field', [
    Variant('Filled', (_) => AioRecipientsField(RecipientsFieldProps(label: 'To', recipients: _recipients, value: ''))),
    Variant(
      'Typing',
      (_) => AioRecipientsField(
        RecipientsFieldProps(
          label: 'To',
          recipients: _recipients,
          value: 'jo',
          suggestions: [Person(name: 'Jonas', address: 'jonas@mail.example')],
        ),
        statesController: WidgetStatesController({WidgetState.focused}),
      ),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Composer', [
    Variant('Empty', (_) => AioComposer(ComposerProps(placeholder: _replyPlaceholder, sendLabel: 'Send', value: ''))),
    Variant(
      'Typed',
      (_) => AioComposer(
        ComposerProps(placeholder: _replyPlaceholder, sendLabel: 'Send', value: 'Yes, 20:00 works. See you there.'),
      ),
    ),
  ]),
  Specimen('Checkbox', [
    for (final value in [false, true])
      Variant(value ? 'On' : 'Off', (_) => AioCheckbox(CheckboxProps(label: 'Renew library books', value: value))),
  ]),
  Specimen('Radio', [
    for (final value in ['Every day', 'Every week'])
      Variant(
        value == 'Every week' ? 'On' : 'Off',
        (_) => AioRadio(RadioProps(label: 'Every week', option: 'Every week', value: value)),
      ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Switch', [
    for (final value in [false, true])
      Variant(value ? 'On' : 'Off', (_) => AioSwitch(SwitchProps(label: 'Show notifications', value: value))),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Select', [
    Variant('Closed', (_) => AioSelect(SelectProps(options: _frequencies, value: 'Every week'))),
    Variant('Open', (_) => AioSelect(SelectProps(options: _frequencies, value: 'Every week'), initiallyOpen: true)),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Segmented control', [
    for (final view in _calendarViews.take(2))
      Variant(view, (_) => AioSegmentedControl(SegmentedControlProps(options: _calendarViews, value: view))),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Slider', [
    for (final value in [30.0, 70.0])
      Variant('${value.round()}', (_) => AioSlider(SliderProps(min: 0, max: 100, value: value))),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Date and time field', [
    Variant('Date', (_) => AioDateAndTimeField(DateTimeFieldProps(kind: DateTimeKind.DATE, value: '2026-12-18'))),
    Variant('Time', (_) => AioDateAndTimeField(DateTimeFieldProps(kind: DateTimeKind.TIME, value: '20:00'))),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Month', [
    Variant('Default', (_) => AioMonth(MonthProps(month: '2026-12', value: '2026-12-18', today: '2026-12-14'))),
  ]),
];
