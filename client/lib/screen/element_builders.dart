/// Every element type of catalog 1 and the milestone 0 widget that draws it, with each
/// component's events wired to the element's `on` (events as protocol/src/catalog names
/// them).
library;

import 'package:flutter/widgets.dart';

import '../components/actions/ask_button.dart';
import '../components/actions/button.dart';
import '../components/actions/icon_button.dart';
import '../components/actions/link_chip.dart';
import '../components/actions/text_action.dart';
import '../components/agent/agent_error.dart';
import '../components/agent/agent_header.dart';
import '../components/agent/agent_panel.dart';
import '../components/agent/agent_screen.dart';
import '../components/agent/agent_sheet.dart';
import '../components/agent/agent_step.dart';
import '../components/agent/answer.dart';
import '../components/agent/answer_actions.dart';
import '../components/agent/answer_cited.dart';
import '../components/agent/choice_reply.dart';
import '../components/agent/confirm_card.dart';
import '../components/agent/context_chip.dart';
import '../components/agent/prompt.dart';
import '../components/agent/sources.dart';
import '../components/agent/steps.dart';
import '../components/agent/suggestions.dart';
import '../components/agent/thinking.dart';
import '../components/basics/app_icon.dart';
import '../components/basics/avatar.dart';
import '../components/basics/divider.dart';
import '../components/basics/state_dot.dart';
import '../components/content/app_tile.dart';
import '../components/content/attachment.dart';
import '../components/content/card.dart';
import '../components/content/chat_message.dart';
import '../components/content/day_separator.dart';
import '../components/content/details.dart';
import '../components/content/empty_state.dart';
import '../components/content/event_row.dart';
import '../components/content/image.dart';
import '../components/content/list_row.dart';
import '../components/content/loading_rows.dart';
import '../components/content/mail.dart';
import '../components/content/mail_row.dart';
import '../components/content/metric.dart';
import '../components/content/option_row.dart';
import '../components/content/quoted_text.dart';
import '../components/content/table.dart';
import '../components/content/widget.dart';
import '../components/feedback/dialog.dart';
import '../components/feedback/menu.dart';
import '../components/feedback/notice.dart';
import '../components/feedback/outbox_status.dart';
import '../components/feedback/progress.dart';
import '../components/feedback/toast.dart';
import '../components/feedback/tooltip.dart';
import '../components/inputs/ask_field.dart';
import '../components/inputs/checkbox.dart';
import '../components/inputs/composer.dart';
import '../components/inputs/date_and_time_field.dart';
import '../components/inputs/month.dart';
import '../components/inputs/radio.dart';
import '../components/inputs/recipients_field.dart';
import '../components/inputs/search_field.dart';
import '../components/inputs/segmented_control.dart';
import '../components/inputs/select.dart';
import '../components/inputs/slider.dart';
import '../components/inputs/switch.dart';
import '../components/inputs/text_field.dart';
import '../components/pressable.dart';
import '../components/shell/breadcrumbs.dart';
import '../components/shell/drawer_edge.dart';
import '../components/shell/drawer_row.dart';
import '../components/shell/greeting.dart';
import '../components/shell/header.dart';
import '../components/shell/section_heading.dart';
import '../components/shell/sidebar_row.dart';
import '../components/shell/tabs.dart';
import '../protocol/catalog.g.dart';
import '../session/action_call.dart';
import 'bindings.dart';
import 'element_context.dart';
import 'layout_elements.dart';
import 'recipient_suggestions.dart';

typedef ElementBuilder = Widget Function(ElementContext element);

const _press = 'press';
const _change = 'change';
const _submit = 'submit';
const _retry = 'retry';
const _value = 'value';

final Map<String, ElementBuilder> elementBuilders = {
  // Layout
  'Screen': buildScreen,
  'Column': buildColumn,
  'Row': buildRow,
  'List': buildList,
  'Embed': buildEmbed,
  'Text': buildText,
  // Basics
  'AppIcon': (e) => AioAppIcon(AppIconProps.fromJson(e.props)),
  'StateDot': (e) => AioStateDot(StateDotProps.fromJson(e.props).state),
  'Avatar': (e) => AioAvatar.of(AvatarProps.fromJson(e.props)),
  'Divider': (e) => const AioDivider(),
  // Actions
  'Button': (e) => AioButton(ButtonProps.fromJson(e.props), onPress: e.on(_press)),
  'IconButton': (e) => AioIconButton(IconButtonProps.fromJson(e.props), onPress: e.on(_press)),
  'TextAction': (e) => AioTextAction(TextActionProps.fromJson(e.props), onPress: e.on(_press)),
  'LinkChip': (e) => AioLinkChip(LinkChipProps.fromJson(e.props), onPress: e.on(_press)),
  'AskButton': (e) => AioAskButton(onPress: e.on(_press)),
  // Inputs
  'AskField': (e) => AioAskField(
    AskFieldProps.fromJson(e.props),
    onChange: e.onValue<String>(_change, _value),
    onSubmit: e.on(_submit),
    onStop: e.on('stop'),
  ),
  'SearchField': (e) => AioSearchField(
    SearchFieldProps.fromJson(e.props),
    onChange: e.onValue<String>(_change, _value),
    onSubmit: e.on(_submit),
  ),
  'TextField': (e) {
    final props = TextFieldProps.fromJson(e.props);
    return AioTextField(
      props,
      isSecret: props.secret ?? false,
      onChange: e.onValue<String>(_change, _value),
      onSubmit: e.on(_submit),
    );
  },
  'RecipientsField': _recipientsField,
  'Composer': (e) => AioComposer(
    ComposerProps.fromJson(e.props),
    onChange: e.onValue<String>(_change, _value),
    onSubmit: e.on(_submit),
    onReplyAll: e.on('replyAll'),
    onForward: e.on('forward'),
    onAttach: e.on('attach'),
  ),
  'Checkbox': (e) => AioCheckbox(CheckboxProps.fromJson(e.props), onChange: e.onValue<bool>(_change, _value)),
  'Radio': (e) => AioRadio(RadioProps.fromJson(e.props), onChange: e.onValue<String>(_change, _value)),
  'Switch': (e) => AioSwitch(SwitchProps.fromJson(e.props), onChange: e.onValue<bool>(_change, _value)),
  'Select': (e) => AioSelect(SelectProps.fromJson(e.props), onChange: e.onValue<String>(_change, _value)),
  'SegmentedControl': (e) =>
      AioSegmentedControl(SegmentedControlProps.fromJson(e.props), onChange: e.onValue<String>(_change, _value)),
  'Slider': (e) => AioSlider(SliderProps.fromJson(e.props), onChange: e.onValue<double>(_change, _value)),
  'DateTimeField': (e) => AioDateAndTimeField(DateTimeFieldProps.fromJson(e.props), onPress: e.on(_press)),
  'Month': (e) => AioMonth(
    MonthProps.fromJson(e.props),
    onChange: e.onValue<String>(_change, _value),
    onPrevious: e.on('previous'),
    onNext: e.on('next'),
  ),
  // Navigation and shell
  'Header': _header,
  'Breadcrumbs': _breadcrumbs,
  'SidebarRow': (e) => AioSidebarRow(SidebarRowProps.fromJson(e.props), onPress: e.on(_press)),
  'DrawerRow': (e) => AioDrawerRow(DrawerRowProps.fromJson(e.props), onPress: e.on(_press)),
  'DrawerEdge': (e) => const AioDrawerEdge(),
  'SectionHeading': (e) => AioSectionHeading(SectionHeadingProps.fromJson(e.props), onPress: e.on(_press)),
  'Greeting': (e) => AioGreeting(GreetingProps.fromJson(e.props)),
  'Tabs': (e) => AioTabs(TabsProps.fromJson(e.props), onChange: e.onValue<String>(_change, _value)),
  // Content
  'Widget': _widget,
  'AppTile': (e) => AioAppTile(AppTileProps.fromJson(e.props), onPress: e.on(_press)),
  'MailRow': (e) => AioMailRow(MailRowProps.fromJson(_selectedWhenOpen(e)), onPress: e.on(_press)),
  'ListRow': (e) => AioListRow(ListRowProps.fromJson(e.props), onPress: e.on(_press)),
  'OptionRow': (e) => AioOptionRow(OptionRowProps.fromJson(e.props), onPress: e.on(_press)),
  'Mail': (e) => AioMail(MailProps.fromJson(e.props), children: e.children()),
  'Attachment': (e) => AioAttachment(AttachmentProps.fromJson(e.props), onOpen: e.on('open')),
  'QuotedText': (e) => AioQuotedText(QuotedTextProps.fromJson(e.props)),
  'Card': (e) => AioCard(CardProps.fromJson(e.props), children: e.children()),
  'EventRow': (e) => AioEventRow(EventRowProps.fromJson(e.props)),
  'Metric': (e) => AioMetric(MetricProps.fromJson(e.props)),
  'Details': (e) => AioDetails(DetailsProps.fromJson(e.props)),
  'Table': (e) => AioTable(TableProps.fromJson(e.props)),
  'ChatMessage': (e) => AioChatMessage(ChatMessageProps.fromJson(e.props), onRetry: e.on(_retry)),
  'DaySeparator': (e) => AioDaySeparator(DaySeparatorProps.fromJson(e.props)),
  // ponytail: no picture until files come (a later milestone); the component draws its empty frame.
  'Image': (e) => AioImage(ImageProps.fromJson(e.props)),
  'EmptyState': (e) => AioEmptyState(EmptyStateProps.fromJson(e.props)),
  'LoadingRows': (e) => const AioLoadingRows(),
  // Feedback and overlays
  'Notice': (e) => AioNotice(NoticeProps.fromJson(e.props)),
  'OutboxStatus': (e) => AioOutboxStatus(OutboxStatusProps.fromJson(e.props), onRetry: e.on(_retry)),
  'Toast': (e) => AioToast(ToastProps.fromJson(e.props), onPress: e.on(_press)),
  'Progress': (e) => AioProgress(ProgressProps.fromJson(e.props)),
  'Menu': (e) => AioMenu(MenuProps.fromJson(e.props), onChange: e.onValue<String>(_change, _value)),
  'Tooltip': (e) => AioTooltip(TooltipProps.fromJson(e.props)),
  'Dialog': (e) => AioDialog(DialogProps.fromJson(e.props), children: e.children()),
  // Agent
  'Prompt': (e) => AioPrompt(PromptProps.fromJson(e.props)),
  'Answer': (e) => AioAnswer(AnswerProps.fromJson(e.props), children: e.children()),
  'AnswerCited': (e) => AioAnswerCited(AnswerCitedProps.fromJson(e.props), children: e.children()),
  'AgentStep': (e) => AioAgentStep(AgentStepProps.fromJson(e.props)),
  'ConfirmCard': (e) =>
      AioConfirmCard(ConfirmCardProps.fromJson(e.props), onCancel: e.on('cancel'), onConfirm: e.on('confirm')),
  'AgentHeader': (e) =>
      AioAgentHeader(AgentHeaderProps.fromJson(e.props), onRestart: e.on('restart'), onClose: e.on('close')),
  'ContextChip': (e) => AioContextChip(ContextChipProps.fromJson(e.props), onRemove: e.on('remove')),
  'Suggestions': (e) =>
      AioSuggestions(SuggestionsProps.fromJson(e.props), onChange: e.onValue<String>(_change, _value)),
  'Thinking': (e) => const AioThinking(),
  'Steps': (e) => AioSteps(StepsProps.fromJson(e.props), children: e.children()),
  'Sources': _sources,
  'ChoiceReply': (e) =>
      AioChoiceReply(ChoiceReplyProps.fromJson(e.props), onChange: e.onValue<String>(_change, _value)),
  'AgentScreen': (e) =>
      AioAgentScreen(AgentScreenProps.fromJson(e.props), onOpen: e.on('open'), children: e.children()),
  'AgentError': (e) => AioAgentError(AgentErrorProps.fromJson(e.props), onRetry: e.on(_retry)),
  'AnswerActions': (e) => AioAnswerActions(onCopy: e.on('copy'), onRetry: e.on(_retry)),
  'AgentSheet': (e) => _agentFrame(e, AioAgentSheet.new),
  'AgentPanel': (e) => _agentFrame(e, AioAgentPanel.new),
};

/// The client handles the Header's trail and home button itself: they move back through
/// the open app's stack and to Home (SPEC 5.3's built-ins). `ask` goes to the element.
Widget _header(ElementContext element) {
  final props = HeaderProps.fromJson(element.props);
  final trailLength = props.trail?.length ?? 0;
  return AioHeader(
    props,
    onHome: element.session.showHome,
    onOpen: (index) => element.session.openTrailPlace(index, trailLength),
    onAsk: element.on('ask'),
  );
}

/// A row whose press opens the screen shown deepest (the desktop's reading pane) is drawn
/// selected, whatever the app sent.
Map<String, dynamic> _selectedWhenOpen(ElementContext element) {
  final opens = element.navigateTarget(_press);
  if (opens == null || opens != element.session.navigation.openScreen) return element.props;
  return {...element.props, 'selected': true};
}

/// The trail's last place is the open screen, so the earlier ones end one before it.
Widget _breadcrumbs(ElementContext element) {
  final props = BreadcrumbsProps.fromJson(element.props);
  return AioBreadcrumbs(props, onOpen: (index) => element.session.openTrailPlace(index, props.trail.length - 1));
}

/// The screen's suggestions narrowed to what is typed, a typed address among them, so
/// typing needs no round trip. Picking one adds that person to the `$bindState` recipients,
/// empties what was typed, then sends `change`.
Widget _recipientsField(ElementContext element) {
  final props = RecipientsFieldProps.fromJson(element.props);
  final suggestions = recipientSuggestions(
    typed: props.value,
    known: props.suggestions ?? const [],
    chosen: props.recipients,
  );
  final addRecipient = element.onValue<Person>(
    _change,
    'recipients',
    toJson: (person) => [for (final chosen in props.recipients) chosen.toJson(), person.toJson()],
  );
  final typedPointer = bindStatePointer(element.rawProps[_value]);
  return AioRecipientsField(
    RecipientsFieldProps(
      label: props.label,
      recipients: props.recipients,
      value: props.value,
      suggestions: suggestions,
    ),
    onChange: element.onValue<String>(_change, _value),
    onPick: addRecipient == null
        ? null
        : (person) {
            if (typedPointer != null) element.session.writeInput(element.screen, typedPointer, '');
            addRecipient(person);
          },
  );
}

/// The Widget component has no press of its own, so pressing goes through a Pressable around it.
Widget _widget(ElementContext element) {
  final face = AioWidget(WidgetProps.fromJson(element.props));
  final onPress = element.on(_press);
  if (onPress == null) return face;
  return Pressable(onPress: onPress, builder: (context, states) => face);
}

/// A source opens its own AIO screen, as the built-in `navigate` does.
Widget _sources(ElementContext element) => AioSources(
  SourcesProps.fromJson(element.props),
  onOpen: (source) =>
      element.session.run(element.screen, ActionCall(action: navigateAction, params: {'screen': source.screen})),
);

typedef _AgentFrame = Widget Function({
  Key? key,
  required Widget header,
  required Widget askField,
  List<Widget> children,
});

/// The agent's sheet and panel take their AgentHeader and AskField children into their own
/// slots; the other children are the conversation.
Widget _agentFrame(ElementContext element, _AgentFrame frame) {
  Widget? header;
  Widget? askField;
  final conversation = <Widget>[];
  for (final child in element.childIds) {
    final widget = element.buildChild(child, element.bindings);
    if (widget == null) continue;
    switch (element.elementType(child)) {
      case 'AgentHeader':
        header ??= widget;
      case 'AskField':
        askField ??= widget;
      default:
        conversation.add(widget);
    }
  }
  return frame(
    header: header ?? const SizedBox.shrink(),
    askField: askField ?? const SizedBox.shrink(),
    children: conversation,
  );
}
