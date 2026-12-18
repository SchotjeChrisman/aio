import 'package:flutter/widgets.dart';

import '../../components/actions/link_chip.dart';
import '../../components/agent/agent_error.dart';
import '../../components/agent/agent_header.dart';
import '../../components/agent/agent_panel.dart';
import '../../components/agent/agent_screen.dart';
import '../../components/agent/agent_sheet.dart';
import '../../components/agent/agent_step.dart';
import '../../components/agent/answer.dart';
import '../../components/agent/answer_actions.dart';
import '../../components/agent/answer_cited.dart';
import '../../components/agent/choice_reply.dart';
import '../../components/agent/context_chip.dart';
import '../../components/agent/prompt.dart';
import '../../components/agent/sources.dart';
import '../../components/agent/steps.dart';
import '../../components/content/event_row.dart';
import '../../components/content/mail_row.dart';
import '../../components/inputs/ask_field.dart';
import '../../protocol/catalog.g.dart';
import '../specimen.dart';

const _sheetSize = Size(360, 430);
const _panelSize = Size(340, 760);

const _question = 'Am I free on Friday evening?';
const _stepsSummary = "Read 2 mails and Friday's calendar  ·  3 steps";
const _citedText =
    'Yes. Nothing is planned after 17:00 [2]. Mara Lind asked about dinner at 19:30 [1], '
    'and Tom asked to make it 20:00 [3].';

final agentConversationSpecimens = [
  Specimen(variantWidth: phoneRowWidth, 'Steps', [
    Variant('Closed', (_) => _steps()),
    Variant('Open', (_) => _steps(initiallyOpen: true)),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Sources', [
    Variant('Closed', (_) => _sources()),
    Variant('Open', (_) => _sources(initiallyOpen: true)),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Choice reply', [
    Variant(
      'Default',
      (_) => AioChoiceReply(
        ChoiceReplyProps(
          question: 'Which Mara do you mean?',
          choices: [
            Person(name: 'Mara Lind'),
            Person(name: 'Mara de Vries'),
          ],
          value: '',
        ),
      ),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Agent screen', [
    Variant('Agenda', (_) => _agendaScreen()),
    Variant('Mails', (_) => _mailsScreen()),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Agent error', [
    Variant(
      'Offline',
      (_) => AioAgentError(
        AgentErrorProps(
          kind: AgentErrorKind.OFFLINE,
          text: 'The agent needs a connection. Questions are not kept for later.',
          retryLabel: 'Try again',
        ),
      ),
    ),
    Variant(
      'Provider',
      (_) => AioAgentError(
        AgentErrorProps(
          kind: AgentErrorKind.PROVIDER,
          text: 'The model provider did not answer.',
          retryLabel: 'Try again',
        ),
      ),
    ),
    Variant(
      'Refused',
      (_) => AioAgentError(
        AgentErrorProps(
          kind: AgentErrorKind.REFUSED,
          text: "AIO did not show the agent's screen: it held an action that changes something.",
        ),
      ),
    ),
  ]),
  Specimen('Answer actions', [Variant('Default', (_) => const AioAnswerActions())]),
  Specimen(variantWidth: _sheetSize.width, 'Agent sheet', [
    Variant('Default', (_) => SizedBox(height: _sheetSize.height, child: _sheet())),
  ]),
  Specimen(variantWidth: _panelSize.width, 'Agent panel', [
    Variant('Default', (_) => SizedBox(height: _panelSize.height, child: _panel())),
  ]),
];

AioSteps _steps({bool initiallyOpen = false}) => AioSteps(
  StepsProps(summary: _stepsSummary),
  initiallyOpen: initiallyOpen,
  children: [
    AioAgentStep(AgentStepProps(text: 'Searched Mail for Friday', done: true)),
    AioAgentStep(AgentStepProps(text: 'Read 2 mails from Mara Lind and Tom Becker', done: true)),
    AioAgentStep(AgentStepProps(text: 'Searched Calendar for Friday 18 December', done: true)),
  ],
);

AioSources _sources({bool initiallyOpen = false}) => AioSources(
  SourcesProps(
    label: '3 sources',
    sources: [
      Source(app: 'Mail', title: 'Mara Lind: Dinner on Friday?', screen: 'mail'),
      Source(app: 'Calendar', title: 'Friday 18 December', screen: 'calendar'),
      Source(app: 'Mail', title: 'Tom Becker: Re: Dinner on Friday?', screen: 'mail'),
    ],
  ),
  initiallyOpen: initiallyOpen,
);

AioAgentScreen _agendaScreen() => AioAgentScreen(
  AgentScreenProps(title: 'Friday 18 December', openLabel: 'Open in Calendar'),
  children: [
    AioEventRow(EventRowProps(time: '14:00', title: 'Dentist', place: 'Main Street 4')),
    AioEventRow(EventRowProps(time: '20:00', title: 'Dinner with Mara, Tom, Jonas', place: 'Harbour', free: true)),
  ],
);

AioAgentScreen _mailsScreen() => AioAgentScreen(
  AgentScreenProps(title: 'Not answered this week', openLabel: 'Open Mail'),
  children: [
    AioMailRow(MailRowProps(sender: 'Mara Lind', subject: 'Dinner on Friday?', time: 'Mon', unread: false)),
    AioMailRow(
      MailRowProps(sender: 'City Library', subject: 'Your loan ends in three days', time: 'Tue', unread: false),
    ),
  ],
);

List<Widget> _answerLinks() => [
  AioLinkChip(LinkChipProps(label: 'Open the mail')),
  AioLinkChip(LinkChipProps(label: 'Show Friday')),
];

AioAgentSheet _sheet() => AioAgentSheet(
  header: AioAgentHeader(AgentHeaderProps(form: AgentForm.PHONE, title: 'Agent')),
  askField: AioAskField(AskFieldProps(placeholder: 'Ask about this mail or search', value: '')),
  children: [
    AioPrompt(PromptProps(text: _question)),
    AioAnswer(
      AnswerProps(text: 'Yes. Nothing is planned after 17:00. Mara Lind asked about dinner at 19:30.'),
      children: _answerLinks(),
    ),
  ],
);

AioAgentPanel _panel() => AioAgentPanel(
  header: AioAgentHeader(AgentHeaderProps(form: AgentForm.DESKTOP, title: 'Agent')),
  askField: AioAskField(AskFieldProps(placeholder: 'Ask about Mail or search', value: '')),
  children: [
    Align(
      alignment: Alignment.centerLeft,
      child: AioContextChip(ContextChipProps(app: 'Mail', label: 'Dinner on Friday?')),
    ),
    AioPrompt(PromptProps(text: _question)),
    _steps(),
    AioAnswerCited(AnswerCitedProps(text: _citedText), children: _answerLinks()),
    _sources(),
    const Align(alignment: Alignment.centerLeft, child: AioAnswerActions()),
  ],
);
