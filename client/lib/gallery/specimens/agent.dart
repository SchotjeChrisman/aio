import 'package:flutter/widgets.dart';

import '../../components/actions/link_chip.dart';
import '../../components/agent/agent_header.dart';
import '../../components/agent/agent_step.dart';
import '../../components/agent/answer.dart';
import '../../components/agent/answer_cited.dart';
import '../../components/agent/confirm_card.dart';
import '../../components/agent/context_chip.dart';
import '../../components/agent/prompt.dart';
import '../../components/agent/suggestions.dart';
import '../../components/agent/thinking.dart';
import '../../protocol/catalog.g.dart';
import '../specimen.dart';

const _answerText = 'Yes. Nothing is planned after 17:00. Mara Lind asked about dinner at 19:30.';
const _citedText =
    'Yes. Nothing is planned after 17:00 [2]. Mara Lind asked about dinner at 19:30 [1], '
    'and Tom asked to make it 20:00 [3].';

final agentSpecimens = [
  Specimen('Link chip', [
    Variant('Default', (_) => AioLinkChip(LinkChipProps(label: 'Open the mail'))),
    Variant(
      'Pressed',
      (_) => AioLinkChip(
        LinkChipProps(label: 'Open the mail'),
        statesController: WidgetStatesController({WidgetState.pressed}),
      ),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Prompt', [
    Variant('Default', (_) => AioPrompt(PromptProps(text: 'Am I free on Friday evening?'))),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Answer', [
    Variant('Default', (_) => AioAnswer(AnswerProps(text: _answerText), children: _answerLinks())),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Answer, cited', [
    Variant('Cited', (_) => AioAnswerCited(AnswerCitedProps(text: _citedText), children: _answerLinks())),
    Variant(
      'Streaming',
      (_) => AioAnswerCited(AnswerCitedProps(text: 'Yes. Nothing is planned after 17:00.', streaming: true)),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Agent step', [
    Variant('Working', (_) => AioAgentStep(AgentStepProps(text: 'Reading 4 mails in Mail'))),
    Variant('Done', (_) => AioAgentStep(AgentStepProps(text: 'Searched Calendar for Friday', done: true))),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Confirm card', [
    Variant('Mail, Waiting', (_) => AioConfirmCard(_mailCard(ConfirmState.WAITING))),
    Variant('Mail, Done', (_) => AioConfirmCard(_mailCard(ConfirmState.DONE))),
    Variant('Mail, Cancelled', (_) => AioConfirmCard(_mailCard(ConfirmState.CANCELLED))),
    Variant('Event, Waiting', (_) => AioConfirmCard(_eventCard)),
    Variant('Delete, Waiting', (_) => AioConfirmCard(_deleteCard)),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Agent header', [
    Variant('Phone', (_) => AioAgentHeader(AgentHeaderProps(form: AgentForm.PHONE, title: 'Agent'))),
    Variant('Desktop', (_) => AioAgentHeader(AgentHeaderProps(form: AgentForm.DESKTOP, title: 'Agent'))),
  ]),
  Specimen('Context chip', [
    Variant('Mail', (_) => AioContextChip(ContextChipProps(app: 'Mail', label: 'Dinner on Friday?'))),
    Variant('Calendar', (_) => AioContextChip(ContextChipProps(app: 'Calendar', label: 'Friday 18 December'))),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Suggestions', [
    Variant(
      'Default',
      (_) => AioSuggestions(
        SuggestionsProps(
          intro: 'Ask about your mail, calendar, contacts and chats.',
          items: ['What is on tomorrow?', 'Unread mail from this week', 'Who have I not answered yet?'],
          value: '',
        ),
      ),
    ),
  ]),
  Specimen('Thinking', [Variant('Default', (_) => const AioThinking())]),
];

List<Widget> _answerLinks() => [
  AioLinkChip(LinkChipProps(label: 'Open the mail')),
  AioLinkChip(LinkChipProps(label: 'Show Friday')),
];

ConfirmCardProps _mailCard(ConfirmState state) => ConfirmCardProps(
  title: 'Send a mail to Mara Lind',
  fields: [
    LabelledValue(label: 'To', value: 'mara@lind.example'),
    LabelledValue(label: 'Subject', value: 'Re: Dinner on Friday?'),
    LabelledValue(label: 'Text', value: 'Yes, 20:00 works. See you there.'),
  ],
  confirmLabel: 'Send',
  confirmIcon: 'send',
  state: state,
  result: state == ConfirmState.DONE ? 'Sent at 10:21' : null,
);

final _eventCard = ConfirmCardProps(
  title: 'Add an event to Calendar',
  fields: [
    LabelledValue(label: 'What', value: 'Dinner with Mara, Tom, Jonas'),
    LabelledValue(label: 'When', value: 'Fri 18 December, 20:00 to 22:00'),
    LabelledValue(label: 'Where', value: 'Harbour'),
  ],
  confirmLabel: 'Add',
  state: ConfirmState.WAITING,
);

final _deleteCard = ConfirmCardProps(
  title: 'Delete 12 mails from City Library',
  fields: [
    LabelledValue(label: 'From', value: 'City Library'),
    LabelledValue(label: 'Mails', value: '12, from March to December'),
    LabelledValue(label: 'Goes to', value: 'The bin of Proton Mail'),
  ],
  confirmLabel: 'Delete',
  confirmIcon: 'delete',
  destructive: true,
  state: ConfirmState.WAITING,
);
