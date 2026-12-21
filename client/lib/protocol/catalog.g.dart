// To parse this JSON data, do
//
//     final agentErrorProps = agentErrorPropsFromJson(jsonString);
//     final agentHeaderProps = agentHeaderPropsFromJson(jsonString);
//     final agentPanelProps = agentPanelPropsFromJson(jsonString);
//     final agentScreenProps = agentScreenPropsFromJson(jsonString);
//     final agentSheetProps = agentSheetPropsFromJson(jsonString);
//     final agentStepProps = agentStepPropsFromJson(jsonString);
//     final answerActionsProps = answerActionsPropsFromJson(jsonString);
//     final answerCitedProps = answerCitedPropsFromJson(jsonString);
//     final answerProps = answerPropsFromJson(jsonString);
//     final appIconProps = appIconPropsFromJson(jsonString);
//     final appTileProps = appTilePropsFromJson(jsonString);
//     final askButtonProps = askButtonPropsFromJson(jsonString);
//     final askFieldProps = askFieldPropsFromJson(jsonString);
//     final attachmentProps = attachmentPropsFromJson(jsonString);
//     final avatarProps = avatarPropsFromJson(jsonString);
//     final breadcrumbsProps = breadcrumbsPropsFromJson(jsonString);
//     final buttonProps = buttonPropsFromJson(jsonString);
//     final cardProps = cardPropsFromJson(jsonString);
//     final chatMessageProps = chatMessagePropsFromJson(jsonString);
//     final checkboxProps = checkboxPropsFromJson(jsonString);
//     final choiceReplyProps = choiceReplyPropsFromJson(jsonString);
//     final columnProps = columnPropsFromJson(jsonString);
//     final composerProps = composerPropsFromJson(jsonString);
//     final confirmCardProps = confirmCardPropsFromJson(jsonString);
//     final contextChipProps = contextChipPropsFromJson(jsonString);
//     final dateTimeFieldProps = dateTimeFieldPropsFromJson(jsonString);
//     final daySeparatorProps = daySeparatorPropsFromJson(jsonString);
//     final detailsProps = detailsPropsFromJson(jsonString);
//     final dialogProps = dialogPropsFromJson(jsonString);
//     final dividerProps = dividerPropsFromJson(jsonString);
//     final drawerEdgeProps = drawerEdgePropsFromJson(jsonString);
//     final drawerRowProps = drawerRowPropsFromJson(jsonString);
//     final embedProps = embedPropsFromJson(jsonString);
//     final emptyStateProps = emptyStatePropsFromJson(jsonString);
//     final eventRowProps = eventRowPropsFromJson(jsonString);
//     final greetingProps = greetingPropsFromJson(jsonString);
//     final headerProps = headerPropsFromJson(jsonString);
//     final iconButtonProps = iconButtonPropsFromJson(jsonString);
//     final imageProps = imagePropsFromJson(jsonString);
//     final linkChipProps = linkChipPropsFromJson(jsonString);
//     final listProps = listPropsFromJson(jsonString);
//     final listRowProps = listRowPropsFromJson(jsonString);
//     final loadingRowsProps = loadingRowsPropsFromJson(jsonString);
//     final mailProps = mailPropsFromJson(jsonString);
//     final mailRowProps = mailRowPropsFromJson(jsonString);
//     final menuProps = menuPropsFromJson(jsonString);
//     final metricProps = metricPropsFromJson(jsonString);
//     final monthProps = monthPropsFromJson(jsonString);
//     final noticeProps = noticePropsFromJson(jsonString);
//     final optionRowProps = optionRowPropsFromJson(jsonString);
//     final outboxStatusProps = outboxStatusPropsFromJson(jsonString);
//     final progressProps = progressPropsFromJson(jsonString);
//     final promptProps = promptPropsFromJson(jsonString);
//     final quotedTextProps = quotedTextPropsFromJson(jsonString);
//     final radioProps = radioPropsFromJson(jsonString);
//     final recipientsFieldProps = recipientsFieldPropsFromJson(jsonString);
//     final rowProps = rowPropsFromJson(jsonString);
//     final screenProps = screenPropsFromJson(jsonString);
//     final searchFieldProps = searchFieldPropsFromJson(jsonString);
//     final sectionHeadingProps = sectionHeadingPropsFromJson(jsonString);
//     final segmentedControlProps = segmentedControlPropsFromJson(jsonString);
//     final selectProps = selectPropsFromJson(jsonString);
//     final sidebarRowProps = sidebarRowPropsFromJson(jsonString);
//     final sliderProps = sliderPropsFromJson(jsonString);
//     final sourcesProps = sourcesPropsFromJson(jsonString);
//     final stateDotProps = stateDotPropsFromJson(jsonString);
//     final stepsProps = stepsPropsFromJson(jsonString);
//     final suggestionsProps = suggestionsPropsFromJson(jsonString);
//     final switchProps = switchPropsFromJson(jsonString);
//     final tableProps = tablePropsFromJson(jsonString);
//     final tabsProps = tabsPropsFromJson(jsonString);
//     final textActionProps = textActionPropsFromJson(jsonString);
//     final textFieldProps = textFieldPropsFromJson(jsonString);
//     final textProps = textPropsFromJson(jsonString);
//     final thinkingProps = thinkingPropsFromJson(jsonString);
//     final toastProps = toastPropsFromJson(jsonString);
//     final tooltipProps = tooltipPropsFromJson(jsonString);
//     final widgetProps = widgetPropsFromJson(jsonString);

import 'dart:convert';

AgentErrorProps agentErrorPropsFromJson(String str) => AgentErrorProps.fromJson(json.decode(str));

String agentErrorPropsToJson(AgentErrorProps data) => json.encode(data.toJson());

AgentHeaderProps agentHeaderPropsFromJson(String str) => AgentHeaderProps.fromJson(json.decode(str));

String agentHeaderPropsToJson(AgentHeaderProps data) => json.encode(data.toJson());

Map<String, dynamic> agentPanelPropsFromJson(String str) =>
    Map.from(json.decode(str)).map((k, v) => MapEntry<String, dynamic>(k, v));

String agentPanelPropsToJson(Map<String, dynamic> data) =>
    json.encode(Map.from(data).map((k, v) => MapEntry<String, dynamic>(k, v)));

AgentScreenProps agentScreenPropsFromJson(String str) => AgentScreenProps.fromJson(json.decode(str));

String agentScreenPropsToJson(AgentScreenProps data) => json.encode(data.toJson());

Map<String, dynamic> agentSheetPropsFromJson(String str) =>
    Map.from(json.decode(str)).map((k, v) => MapEntry<String, dynamic>(k, v));

String agentSheetPropsToJson(Map<String, dynamic> data) =>
    json.encode(Map.from(data).map((k, v) => MapEntry<String, dynamic>(k, v)));

AgentStepProps agentStepPropsFromJson(String str) => AgentStepProps.fromJson(json.decode(str));

String agentStepPropsToJson(AgentStepProps data) => json.encode(data.toJson());

Map<String, dynamic> answerActionsPropsFromJson(String str) =>
    Map.from(json.decode(str)).map((k, v) => MapEntry<String, dynamic>(k, v));

String answerActionsPropsToJson(Map<String, dynamic> data) =>
    json.encode(Map.from(data).map((k, v) => MapEntry<String, dynamic>(k, v)));

AnswerCitedProps answerCitedPropsFromJson(String str) => AnswerCitedProps.fromJson(json.decode(str));

String answerCitedPropsToJson(AnswerCitedProps data) => json.encode(data.toJson());

AnswerProps answerPropsFromJson(String str) => AnswerProps.fromJson(json.decode(str));

String answerPropsToJson(AnswerProps data) => json.encode(data.toJson());

AppIconProps appIconPropsFromJson(String str) => AppIconProps.fromJson(json.decode(str));

String appIconPropsToJson(AppIconProps data) => json.encode(data.toJson());

AppTileProps appTilePropsFromJson(String str) => AppTileProps.fromJson(json.decode(str));

String appTilePropsToJson(AppTileProps data) => json.encode(data.toJson());

Map<String, dynamic> askButtonPropsFromJson(String str) =>
    Map.from(json.decode(str)).map((k, v) => MapEntry<String, dynamic>(k, v));

String askButtonPropsToJson(Map<String, dynamic> data) =>
    json.encode(Map.from(data).map((k, v) => MapEntry<String, dynamic>(k, v)));

AskFieldProps askFieldPropsFromJson(String str) => AskFieldProps.fromJson(json.decode(str));

String askFieldPropsToJson(AskFieldProps data) => json.encode(data.toJson());

AttachmentProps attachmentPropsFromJson(String str) => AttachmentProps.fromJson(json.decode(str));

String attachmentPropsToJson(AttachmentProps data) => json.encode(data.toJson());

AvatarProps avatarPropsFromJson(String str) => AvatarProps.fromJson(json.decode(str));

String avatarPropsToJson(AvatarProps data) => json.encode(data.toJson());

BreadcrumbsProps breadcrumbsPropsFromJson(String str) => BreadcrumbsProps.fromJson(json.decode(str));

String breadcrumbsPropsToJson(BreadcrumbsProps data) => json.encode(data.toJson());

ButtonProps buttonPropsFromJson(String str) => ButtonProps.fromJson(json.decode(str));

String buttonPropsToJson(ButtonProps data) => json.encode(data.toJson());

CardProps cardPropsFromJson(String str) => CardProps.fromJson(json.decode(str));

String cardPropsToJson(CardProps data) => json.encode(data.toJson());

ChatMessageProps chatMessagePropsFromJson(String str) => ChatMessageProps.fromJson(json.decode(str));

String chatMessagePropsToJson(ChatMessageProps data) => json.encode(data.toJson());

CheckboxProps checkboxPropsFromJson(String str) => CheckboxProps.fromJson(json.decode(str));

String checkboxPropsToJson(CheckboxProps data) => json.encode(data.toJson());

ChoiceReplyProps choiceReplyPropsFromJson(String str) => ChoiceReplyProps.fromJson(json.decode(str));

String choiceReplyPropsToJson(ChoiceReplyProps data) => json.encode(data.toJson());

ColumnProps columnPropsFromJson(String str) => ColumnProps.fromJson(json.decode(str));

String columnPropsToJson(ColumnProps data) => json.encode(data.toJson());

ComposerProps composerPropsFromJson(String str) => ComposerProps.fromJson(json.decode(str));

String composerPropsToJson(ComposerProps data) => json.encode(data.toJson());

ConfirmCardProps confirmCardPropsFromJson(String str) => ConfirmCardProps.fromJson(json.decode(str));

String confirmCardPropsToJson(ConfirmCardProps data) => json.encode(data.toJson());

ContextChipProps contextChipPropsFromJson(String str) => ContextChipProps.fromJson(json.decode(str));

String contextChipPropsToJson(ContextChipProps data) => json.encode(data.toJson());

DateTimeFieldProps dateTimeFieldPropsFromJson(String str) => DateTimeFieldProps.fromJson(json.decode(str));

String dateTimeFieldPropsToJson(DateTimeFieldProps data) => json.encode(data.toJson());

DaySeparatorProps daySeparatorPropsFromJson(String str) => DaySeparatorProps.fromJson(json.decode(str));

String daySeparatorPropsToJson(DaySeparatorProps data) => json.encode(data.toJson());

DetailsProps detailsPropsFromJson(String str) => DetailsProps.fromJson(json.decode(str));

String detailsPropsToJson(DetailsProps data) => json.encode(data.toJson());

DialogProps dialogPropsFromJson(String str) => DialogProps.fromJson(json.decode(str));

String dialogPropsToJson(DialogProps data) => json.encode(data.toJson());

Map<String, dynamic> dividerPropsFromJson(String str) =>
    Map.from(json.decode(str)).map((k, v) => MapEntry<String, dynamic>(k, v));

String dividerPropsToJson(Map<String, dynamic> data) =>
    json.encode(Map.from(data).map((k, v) => MapEntry<String, dynamic>(k, v)));

Map<String, dynamic> drawerEdgePropsFromJson(String str) =>
    Map.from(json.decode(str)).map((k, v) => MapEntry<String, dynamic>(k, v));

String drawerEdgePropsToJson(Map<String, dynamic> data) =>
    json.encode(Map.from(data).map((k, v) => MapEntry<String, dynamic>(k, v)));

DrawerRowProps drawerRowPropsFromJson(String str) => DrawerRowProps.fromJson(json.decode(str));

String drawerRowPropsToJson(DrawerRowProps data) => json.encode(data.toJson());

EmbedProps embedPropsFromJson(String str) => EmbedProps.fromJson(json.decode(str));

String embedPropsToJson(EmbedProps data) => json.encode(data.toJson());

EmptyStateProps emptyStatePropsFromJson(String str) => EmptyStateProps.fromJson(json.decode(str));

String emptyStatePropsToJson(EmptyStateProps data) => json.encode(data.toJson());

EventRowProps eventRowPropsFromJson(String str) => EventRowProps.fromJson(json.decode(str));

String eventRowPropsToJson(EventRowProps data) => json.encode(data.toJson());

GreetingProps greetingPropsFromJson(String str) => GreetingProps.fromJson(json.decode(str));

String greetingPropsToJson(GreetingProps data) => json.encode(data.toJson());

HeaderProps headerPropsFromJson(String str) => HeaderProps.fromJson(json.decode(str));

String headerPropsToJson(HeaderProps data) => json.encode(data.toJson());

IconButtonProps iconButtonPropsFromJson(String str) => IconButtonProps.fromJson(json.decode(str));

String iconButtonPropsToJson(IconButtonProps data) => json.encode(data.toJson());

ImageProps imagePropsFromJson(String str) => ImageProps.fromJson(json.decode(str));

String imagePropsToJson(ImageProps data) => json.encode(data.toJson());

LinkChipProps linkChipPropsFromJson(String str) => LinkChipProps.fromJson(json.decode(str));

String linkChipPropsToJson(LinkChipProps data) => json.encode(data.toJson());

ListProps listPropsFromJson(String str) => ListProps.fromJson(json.decode(str));

String listPropsToJson(ListProps data) => json.encode(data.toJson());

ListRowProps listRowPropsFromJson(String str) => ListRowProps.fromJson(json.decode(str));

String listRowPropsToJson(ListRowProps data) => json.encode(data.toJson());

Map<String, dynamic> loadingRowsPropsFromJson(String str) =>
    Map.from(json.decode(str)).map((k, v) => MapEntry<String, dynamic>(k, v));

String loadingRowsPropsToJson(Map<String, dynamic> data) =>
    json.encode(Map.from(data).map((k, v) => MapEntry<String, dynamic>(k, v)));

MailProps mailPropsFromJson(String str) => MailProps.fromJson(json.decode(str));

String mailPropsToJson(MailProps data) => json.encode(data.toJson());

MailRowProps mailRowPropsFromJson(String str) => MailRowProps.fromJson(json.decode(str));

String mailRowPropsToJson(MailRowProps data) => json.encode(data.toJson());

MenuProps menuPropsFromJson(String str) => MenuProps.fromJson(json.decode(str));

String menuPropsToJson(MenuProps data) => json.encode(data.toJson());

MetricProps metricPropsFromJson(String str) => MetricProps.fromJson(json.decode(str));

String metricPropsToJson(MetricProps data) => json.encode(data.toJson());

MonthProps monthPropsFromJson(String str) => MonthProps.fromJson(json.decode(str));

String monthPropsToJson(MonthProps data) => json.encode(data.toJson());

NoticeProps noticePropsFromJson(String str) => NoticeProps.fromJson(json.decode(str));

String noticePropsToJson(NoticeProps data) => json.encode(data.toJson());

OptionRowProps optionRowPropsFromJson(String str) => OptionRowProps.fromJson(json.decode(str));

String optionRowPropsToJson(OptionRowProps data) => json.encode(data.toJson());

OutboxStatusProps outboxStatusPropsFromJson(String str) => OutboxStatusProps.fromJson(json.decode(str));

String outboxStatusPropsToJson(OutboxStatusProps data) => json.encode(data.toJson());

ProgressProps progressPropsFromJson(String str) => ProgressProps.fromJson(json.decode(str));

String progressPropsToJson(ProgressProps data) => json.encode(data.toJson());

PromptProps promptPropsFromJson(String str) => PromptProps.fromJson(json.decode(str));

String promptPropsToJson(PromptProps data) => json.encode(data.toJson());

QuotedTextProps quotedTextPropsFromJson(String str) => QuotedTextProps.fromJson(json.decode(str));

String quotedTextPropsToJson(QuotedTextProps data) => json.encode(data.toJson());

RadioProps radioPropsFromJson(String str) => RadioProps.fromJson(json.decode(str));

String radioPropsToJson(RadioProps data) => json.encode(data.toJson());

RecipientsFieldProps recipientsFieldPropsFromJson(String str) => RecipientsFieldProps.fromJson(json.decode(str));

String recipientsFieldPropsToJson(RecipientsFieldProps data) => json.encode(data.toJson());

RowProps rowPropsFromJson(String str) => RowProps.fromJson(json.decode(str));

String rowPropsToJson(RowProps data) => json.encode(data.toJson());

Map<String, dynamic> screenPropsFromJson(String str) =>
    Map.from(json.decode(str)).map((k, v) => MapEntry<String, dynamic>(k, v));

String screenPropsToJson(Map<String, dynamic> data) =>
    json.encode(Map.from(data).map((k, v) => MapEntry<String, dynamic>(k, v)));

SearchFieldProps searchFieldPropsFromJson(String str) => SearchFieldProps.fromJson(json.decode(str));

String searchFieldPropsToJson(SearchFieldProps data) => json.encode(data.toJson());

SectionHeadingProps sectionHeadingPropsFromJson(String str) => SectionHeadingProps.fromJson(json.decode(str));

String sectionHeadingPropsToJson(SectionHeadingProps data) => json.encode(data.toJson());

SegmentedControlProps segmentedControlPropsFromJson(String str) => SegmentedControlProps.fromJson(json.decode(str));

String segmentedControlPropsToJson(SegmentedControlProps data) => json.encode(data.toJson());

SelectProps selectPropsFromJson(String str) => SelectProps.fromJson(json.decode(str));

String selectPropsToJson(SelectProps data) => json.encode(data.toJson());

SidebarRowProps sidebarRowPropsFromJson(String str) => SidebarRowProps.fromJson(json.decode(str));

String sidebarRowPropsToJson(SidebarRowProps data) => json.encode(data.toJson());

SliderProps sliderPropsFromJson(String str) => SliderProps.fromJson(json.decode(str));

String sliderPropsToJson(SliderProps data) => json.encode(data.toJson());

SourcesProps sourcesPropsFromJson(String str) => SourcesProps.fromJson(json.decode(str));

String sourcesPropsToJson(SourcesProps data) => json.encode(data.toJson());

StateDotProps stateDotPropsFromJson(String str) => StateDotProps.fromJson(json.decode(str));

String stateDotPropsToJson(StateDotProps data) => json.encode(data.toJson());

StepsProps stepsPropsFromJson(String str) => StepsProps.fromJson(json.decode(str));

String stepsPropsToJson(StepsProps data) => json.encode(data.toJson());

SuggestionsProps suggestionsPropsFromJson(String str) => SuggestionsProps.fromJson(json.decode(str));

String suggestionsPropsToJson(SuggestionsProps data) => json.encode(data.toJson());

SwitchProps switchPropsFromJson(String str) => SwitchProps.fromJson(json.decode(str));

String switchPropsToJson(SwitchProps data) => json.encode(data.toJson());

TableProps tablePropsFromJson(String str) => TableProps.fromJson(json.decode(str));

String tablePropsToJson(TableProps data) => json.encode(data.toJson());

TabsProps tabsPropsFromJson(String str) => TabsProps.fromJson(json.decode(str));

String tabsPropsToJson(TabsProps data) => json.encode(data.toJson());

TextActionProps textActionPropsFromJson(String str) => TextActionProps.fromJson(json.decode(str));

String textActionPropsToJson(TextActionProps data) => json.encode(data.toJson());

TextFieldProps textFieldPropsFromJson(String str) => TextFieldProps.fromJson(json.decode(str));

String textFieldPropsToJson(TextFieldProps data) => json.encode(data.toJson());

TextProps textPropsFromJson(String str) => TextProps.fromJson(json.decode(str));

String textPropsToJson(TextProps data) => json.encode(data.toJson());

Map<String, dynamic> thinkingPropsFromJson(String str) =>
    Map.from(json.decode(str)).map((k, v) => MapEntry<String, dynamic>(k, v));

String thinkingPropsToJson(Map<String, dynamic> data) =>
    json.encode(Map.from(data).map((k, v) => MapEntry<String, dynamic>(k, v)));

ToastProps toastPropsFromJson(String str) => ToastProps.fromJson(json.decode(str));

String toastPropsToJson(ToastProps data) => json.encode(data.toJson());

TooltipProps tooltipPropsFromJson(String str) => TooltipProps.fromJson(json.decode(str));

String tooltipPropsToJson(TooltipProps data) => json.encode(data.toJson());

WidgetProps widgetPropsFromJson(String str) => WidgetProps.fromJson(json.decode(str));

String widgetPropsToJson(WidgetProps data) => json.encode(data.toJson());

///`retry_label` ("Try again") sends `retry`.
class AgentErrorProps {
  final AgentErrorKind kind;
  final String? retryLabel;
  final String text;

  AgentErrorProps({required this.kind, this.retryLabel, required this.text});

  factory AgentErrorProps.fromJson(Map<String, dynamic> json) => AgentErrorProps(
    kind: agentErrorKindValues.map[json["kind"]]!,
    retryLabel: json["retryLabel"],
    text: json["text"],
  );

  Map<String, dynamic> toJson() => {"kind": agentErrorKindValues.reverse[kind], "retryLabel": retryLabel, "text": text};
}

enum AgentErrorKind { OFFLINE, PROVIDER, REFUSED }

final agentErrorKindValues = EnumValues({
  "Offline": AgentErrorKind.OFFLINE,
  "Provider": AgentErrorKind.PROVIDER,
  "Refused": AgentErrorKind.REFUSED,
});

///Title and the new-conversation button, which sends `restart`; on the phone also a close
///button, which sends `close`.
class AgentHeaderProps {
  final AgentForm form;
  final String title;

  AgentHeaderProps({required this.form, required this.title});

  factory AgentHeaderProps.fromJson(Map<String, dynamic> json) =>
      AgentHeaderProps(form: agentFormValues.map[json["form"]]!, title: json["title"]);

  Map<String, dynamic> toJson() => {"form": agentFormValues.reverse[form], "title": title};
}

enum AgentForm { DESKTOP, PHONE }

final agentFormValues = EnumValues({"Desktop": AgentForm.DESKTOP, "Phone": AgentForm.PHONE});

///A screen the agent drew, framed as the agent's; its content is its children and
///`open_label` ("Open in Calendar") sends `open`.
class AgentScreenProps {
  final String? openLabel;
  final String title;

  AgentScreenProps({this.openLabel, required this.title});

  factory AgentScreenProps.fromJson(Map<String, dynamic> json) =>
      AgentScreenProps(openLabel: json["openLabel"], title: json["title"]);

  Map<String, dynamic> toJson() => {"openLabel": openLabel, "title": title};
}

class AgentStepProps {
  final bool? done;
  final String text;

  AgentStepProps({this.done, required this.text});

  factory AgentStepProps.fromJson(Map<String, dynamic> json) => AgentStepProps(done: json["done"], text: json["text"]);

  Map<String, dynamic> toJson() => {"done": done, "text": text};
}

///An answer citing its sources as `[n]`; `streaming` shows the caret while it grows.
class AnswerCitedProps {
  final bool? streaming;
  final String text;

  AnswerCitedProps({this.streaming, required this.text});

  factory AnswerCitedProps.fromJson(Map<String, dynamic> json) =>
      AnswerCitedProps(streaming: json["streaming"], text: json["text"]);

  Map<String, dynamic> toJson() => {"streaming": streaming, "text": text};
}

///Plain text, never markdown; its link chips are its children.
class AnswerProps {
  final String text;

  AnswerProps({required this.text});

  factory AnswerProps.fromJson(Map<String, dynamic> json) => AnswerProps(text: json["text"]);

  Map<String, dynamic> toJson() => {"text": text};
}

///An app's glyph on its tile. `app` names a glyph of the client's set; a name the set
///lacks draws a plain tile.
class AppIconProps {
  final String app;
  final Badge? badge;
  final AppIconSize size;

  AppIconProps({required this.app, this.badge, required this.size});

  factory AppIconProps.fromJson(Map<String, dynamic> json) =>
      AppIconProps(app: json["app"], badge: badgeValues.map[json["badge"]], size: appIconSizeValues.map[json["size"]]!);

  Map<String, dynamic> toJson() => {
    "app": app,
    "badge": badgeValues.reverse[badge],
    "size": appIconSizeValues.reverse[size],
  };
}

///The mark on an app or row that something waits: new items, or something due.
enum Badge { DUE, NEW }

final badgeValues = EnumValues({"Due": Badge.DUE, "New": Badge.NEW});

enum AppIconSize { LARGE, SMALL }

final appIconSizeValues = EnumValues({"Large": AppIconSize.LARGE, "Small": AppIconSize.SMALL});

///It sends `press`.
class AppTileProps {
  final String app;
  final Badge? badge;
  final String label;

  AppTileProps({required this.app, this.badge, required this.label});

  factory AppTileProps.fromJson(Map<String, dynamic> json) =>
      AppTileProps(app: json["app"], badge: badgeValues.map[json["badge"]], label: json["label"]);

  Map<String, dynamic> toJson() => {"app": app, "badge": badgeValues.reverse[badge], "label": label};
}

///The agent's field, with the gradient ring; `busy` while the agent answers, when its
///stop button sends `stop`.
class AskFieldProps {
  final bool? busy;
  final String placeholder;
  final String value;

  AskFieldProps({this.busy, required this.placeholder, required this.value});

  factory AskFieldProps.fromJson(Map<String, dynamic> json) =>
      AskFieldProps(busy: json["busy"], placeholder: json["placeholder"], value: json["value"]);

  Map<String, dynamic> toJson() => {"busy": busy, "placeholder": placeholder, "value": value};
}

///`size` is already written out ("240 KB"); pressing it sends `open`.
class AttachmentProps {
  final String name;
  final String size;

  AttachmentProps({required this.name, required this.size});

  factory AttachmentProps.fromJson(Map<String, dynamic> json) =>
      AttachmentProps(name: json["name"], size: json["size"]);

  Map<String, dynamic> toJson() => {"name": name, "size": size};
}

///A person's initials in a circle; the client takes the initials from the name.
class AvatarProps {
  final String name;
  final AvatarSize size;

  AvatarProps({required this.name, required this.size});

  factory AvatarProps.fromJson(Map<String, dynamic> json) =>
      AvatarProps(name: json["name"], size: avatarSizeValues.map[json["size"]]!);

  Map<String, dynamic> toJson() => {"name": name, "size": avatarSizeValues.reverse[size]};
}

enum AvatarSize { LARGE, MEDIUM, SMALL }

final avatarSizeValues = EnumValues({
  "Large": AvatarSize.LARGE,
  "Medium": AvatarSize.MEDIUM,
  "Small": AvatarSize.SMALL,
});

///Places from the app down to the current one; each but the last sends `open` with
///its index.
class BreadcrumbsProps {
  final List<String> trail;

  BreadcrumbsProps({required this.trail});

  factory BreadcrumbsProps.fromJson(Map<String, dynamic> json) =>
      BreadcrumbsProps(trail: List<String>.from(json["trail"].map((x) => x)));

  Map<String, dynamic> toJson() => {"trail": List<dynamic>.from(trail.map((x) => x))};
}

///`icon` names a Lucide icon.
class ButtonProps {
  final bool? disabled;
  final String? icon;
  final ButtonKind kind;
  final String label;

  ButtonProps({this.disabled, this.icon, required this.kind, required this.label});

  factory ButtonProps.fromJson(Map<String, dynamic> json) => ButtonProps(
    disabled: json["disabled"],
    icon: json["icon"],
    kind: buttonKindValues.map[json["kind"]]!,
    label: json["label"],
  );

  Map<String, dynamic> toJson() => {
    "disabled": disabled,
    "icon": icon,
    "kind": buttonKindValues.reverse[kind],
    "label": label,
  };
}

enum ButtonKind { DESTRUCTIVE, PRIMARY, QUIET, SECONDARY }

final buttonKindValues = EnumValues({
  "Destructive": ButtonKind.DESTRUCTIVE,
  "Primary": ButtonKind.PRIMARY,
  "Quiet": ButtonKind.QUIET,
  "Secondary": ButtonKind.SECONDARY,
});

///A titled card; its rows are its children.
class CardProps {
  final String? note;
  final String title;

  CardProps({this.note, required this.title});

  factory CardProps.fromJson(Map<String, dynamic> json) => CardProps(note: json["note"], title: json["title"]);

  Map<String, dynamic> toJson() => {"note": note, "title": title};
}

///`status` shows on the user's own messages only; a failed one sends `retry`.
class ChatMessageProps {
  final bool? mine;
  final MessageStatus? status;
  final String text;
  final String time;

  ChatMessageProps({this.mine, this.status, required this.text, required this.time});

  factory ChatMessageProps.fromJson(Map<String, dynamic> json) => ChatMessageProps(
    mine: json["mine"],
    status: messageStatusValues.map[json["status"]],
    text: json["text"],
    time: json["time"],
  );

  Map<String, dynamic> toJson() => {
    "mine": mine,
    "status": messageStatusValues.reverse[status],
    "text": text,
    "time": time,
  };
}

enum MessageStatus { FAILED, READ, SENT, WAITING }

final messageStatusValues = EnumValues({
  "Failed": MessageStatus.FAILED,
  "Read": MessageStatus.READ,
  "Sent": MessageStatus.SENT,
  "Waiting": MessageStatus.WAITING,
});

class CheckboxProps {
  final String label;
  final bool value;

  CheckboxProps({required this.label, required this.value});

  factory CheckboxProps.fromJson(Map<String, dynamic> json) =>
      CheckboxProps(label: json["label"], value: json["value"]);

  Map<String, dynamic> toJson() => {"label": label, "value": value};
}

///Picking a person writes the name to `value` and sends `change`.
class ChoiceReplyProps {
  final List<Person> choices;
  final String question;
  final String value;

  ChoiceReplyProps({required this.choices, required this.question, required this.value});

  factory ChoiceReplyProps.fromJson(Map<String, dynamic> json) => ChoiceReplyProps(
    choices: List<Person>.from(json["choices"].map((x) => Person.fromJson(x))),
    question: json["question"],
    value: json["value"],
  );

  Map<String, dynamic> toJson() => {
    "choices": List<dynamic>.from(choices.map((x) => x.toJson())),
    "question": question,
    "value": value,
  };
}

///Someone shown by name, with an address when there is one.
class Person {
  final String? address;
  final String name;

  Person({this.address, required this.name});

  factory Person.fromJson(Map<String, dynamic> json) => Person(address: json["address"], name: json["name"]);

  Map<String, dynamic> toJson() => {"address": address, "name": name};
}

class ColumnProps {
  ///Space between children, a step of the spacing scale; none when absent.
  final int? gap;

  ColumnProps({this.gap});

  factory ColumnProps.fromJson(Map<String, dynamic> json) => ColumnProps(gap: json["gap"]);

  Map<String, dynamic> toJson() => {"gap": gap};
}

///It sends `submit`, and from its tools `replyAll`, `forward` and `attach`.
class ComposerProps {
  final String placeholder;
  final String sendLabel;
  final String value;

  ComposerProps({required this.placeholder, required this.sendLabel, required this.value});

  factory ComposerProps.fromJson(Map<String, dynamic> json) =>
      ComposerProps(placeholder: json["placeholder"], sendLabel: json["sendLabel"], value: json["value"]);

  Map<String, dynamic> toJson() => {"placeholder": placeholder, "sendLabel": sendLabel, "value": value};
}

///A change the agent prepared, drawn by the runner from the stored params. Waiting, it
///sends `cancel` or `confirm`; done, it shows `result` ("Sent at 10:21").
class ConfirmCardProps {
  final String? confirmIcon;
  final String confirmLabel;
  final bool? destructive;
  final List<LabelledValue> fields;
  final String? result;
  final ConfirmState state;
  final String title;

  ConfirmCardProps({
    this.confirmIcon,
    required this.confirmLabel,
    this.destructive,
    required this.fields,
    this.result,
    required this.state,
    required this.title,
  });

  factory ConfirmCardProps.fromJson(Map<String, dynamic> json) => ConfirmCardProps(
    confirmIcon: json["confirmIcon"],
    confirmLabel: json["confirmLabel"],
    destructive: json["destructive"],
    fields: List<LabelledValue>.from(json["fields"].map((x) => LabelledValue.fromJson(x))),
    result: json["result"],
    state: confirmStateValues.map[json["state"]]!,
    title: json["title"],
  );

  Map<String, dynamic> toJson() => {
    "confirmIcon": confirmIcon,
    "confirmLabel": confirmLabel,
    "destructive": destructive,
    "fields": List<dynamic>.from(fields.map((x) => x.toJson())),
    "result": result,
    "state": confirmStateValues.reverse[state],
    "title": title,
  };
}

///A label and its value, as in contact details or a confirm card's fields.
class LabelledValue {
  final String label;
  final String value;

  LabelledValue({required this.label, required this.value});

  factory LabelledValue.fromJson(Map<String, dynamic> json) =>
      LabelledValue(label: json["label"], value: json["value"]);

  Map<String, dynamic> toJson() => {"label": label, "value": value};
}

enum ConfirmState { CANCELLED, DONE, WAITING }

final confirmStateValues = EnumValues({
  "Cancelled": ConfirmState.CANCELLED,
  "Done": ConfirmState.DONE,
  "Waiting": ConfirmState.WAITING,
});

///What the agent was asked about; its cross sends `remove`.
class ContextChipProps {
  final String app;
  final String label;

  ContextChipProps({required this.app, required this.label});

  factory ContextChipProps.fromJson(Map<String, dynamic> json) =>
      ContextChipProps(app: json["app"], label: json["label"]);

  Map<String, dynamic> toJson() => {"app": app, "label": label};
}

///`value` is an ISO 8601 date (`2026-12-18`) or time (`20:00`); the client writes it
///out in the user's language. Pressing it sends `press`, for the screen to offer a picker.
class DateTimeFieldProps {
  final DateTimeKind kind;
  final String value;

  DateTimeFieldProps({required this.kind, required this.value});

  factory DateTimeFieldProps.fromJson(Map<String, dynamic> json) =>
      DateTimeFieldProps(kind: dateTimeKindValues.map[json["kind"]]!, value: json["value"]);

  Map<String, dynamic> toJson() => {"kind": dateTimeKindValues.reverse[kind], "value": value};
}

enum DateTimeKind { DATE, TIME }

final dateTimeKindValues = EnumValues({"Date": DateTimeKind.DATE, "Time": DateTimeKind.TIME});

class DaySeparatorProps {
  final String text;

  DaySeparatorProps({required this.text});

  factory DaySeparatorProps.fromJson(Map<String, dynamic> json) => DaySeparatorProps(text: json["text"]);

  Map<String, dynamic> toJson() => {"text": text};
}

class DetailsProps {
  final List<LabelledValue> rows;

  DetailsProps({required this.rows});

  factory DetailsProps.fromJson(Map<String, dynamic> json) =>
      DetailsProps(rows: List<LabelledValue>.from(json["rows"].map((x) => LabelledValue.fromJson(x))));

  Map<String, dynamic> toJson() => {"rows": List<dynamic>.from(rows.map((x) => x.toJson()))};
}

///Its buttons are its children.
class DialogProps {
  final DialogForm form;
  final String text;
  final String title;

  DialogProps({required this.form, required this.text, required this.title});

  factory DialogProps.fromJson(Map<String, dynamic> json) =>
      DialogProps(form: dialogFormValues.map[json["form"]]!, text: json["text"], title: json["title"]);

  Map<String, dynamic> toJson() => {"form": dialogFormValues.reverse[form], "text": text, "title": title};
}

enum DialogForm { CENTRED, SHEET }

final dialogFormValues = EnumValues({"Centred": DialogForm.CENTRED, "Sheet": DialogForm.SHEET});

///It sends `press`.
class DrawerRowProps {
  final String app;
  final Badge? badge;
  final String label;

  DrawerRowProps({required this.app, this.badge, required this.label});

  factory DrawerRowProps.fromJson(Map<String, dynamic> json) =>
      DrawerRowProps(app: json["app"], badge: badgeValues.map[json["badge"]], label: json["label"]);

  Map<String, dynamic> toJson() => {"app": app, "badge": badgeValues.reverse[badge], "label": label};
}

///Places another screen inside this one; the client opens it as its own screen.
class EmbedProps {
  final String screen;

  EmbedProps({required this.screen});

  factory EmbedProps.fromJson(Map<String, dynamic> json) => EmbedProps(screen: json["screen"]);

  Map<String, dynamic> toJson() => {"screen": screen};
}

class EmptyStateProps {
  final String text;
  final String title;

  EmptyStateProps({required this.text, required this.title});

  factory EmptyStateProps.fromJson(Map<String, dynamic> json) =>
      EmptyStateProps(text: json["text"], title: json["title"]);

  Map<String, dynamic> toJson() => {"text": text, "title": title};
}

class EventRowProps {
  final bool? free;
  final String? place;
  final String time;
  final String title;

  EventRowProps({this.free, this.place, required this.time, required this.title});

  factory EventRowProps.fromJson(Map<String, dynamic> json) =>
      EventRowProps(free: json["free"], place: json["place"], time: json["time"], title: json["title"]);

  Map<String, dynamic> toJson() => {"free": free, "place": place, "time": time, "title": title};
}

class GreetingProps {
  final String date;
  final String greeting;

  GreetingProps({required this.date, required this.greeting});

  factory GreetingProps.fromJson(Map<String, dynamic> json) =>
      GreetingProps(date: json["date"], greeting: json["greeting"]);

  Map<String, dynamic> toJson() => {"date": date, "greeting": greeting};
}

///The screen's top bar: home button (phone), the trail of places before this one, the
///title, an optional note ("3 unread") and the Ask button on app screens of the phone.
///It sends `home`, `open` with the index of a place in the trail, and `ask`.
class HeaderProps {
  final String? note;
  final HeaderPlace place;
  final String title;
  final List<String>? trail;

  HeaderProps({this.note, required this.place, required this.title, this.trail});

  factory HeaderProps.fromJson(Map<String, dynamic> json) => HeaderProps(
    note: json["note"],
    place: headerPlaceValues.map[json["place"]]!,
    title: json["title"],
    trail: json["trail"] == null ? [] : List<String>.from(json["trail"]!.map((x) => x)),
  );

  Map<String, dynamic> toJson() => {
    "note": note,
    "place": headerPlaceValues.reverse[place],
    "title": title,
    "trail": trail == null ? [] : List<dynamic>.from(trail!.map((x) => x)),
  };
}

enum HeaderPlace { APP, DEEP, DESKTOP, HOME }

final headerPlaceValues = EnumValues({
  "App": HeaderPlace.APP,
  "Deep": HeaderPlace.DEEP,
  "Desktop": HeaderPlace.DESKTOP,
  "Home": HeaderPlace.HOME,
});

///`label` is what a screen reader says and the tooltip shows.
class IconButtonProps {
  final bool? disabled;
  final String icon;
  final IconButtonKind kind;
  final String label;

  IconButtonProps({this.disabled, required this.icon, required this.kind, required this.label});

  factory IconButtonProps.fromJson(Map<String, dynamic> json) => IconButtonProps(
    disabled: json["disabled"],
    icon: json["icon"],
    kind: iconButtonKindValues.map[json["kind"]]!,
    label: json["label"],
  );

  Map<String, dynamic> toJson() => {
    "disabled": disabled,
    "icon": icon,
    "kind": iconButtonKindValues.reverse[kind],
    "label": label,
  };
}

enum IconButtonKind { OUTLINED, PLAIN }

final iconButtonKindValues = EnumValues({"Outlined": IconButtonKind.OUTLINED, "Plain": IconButtonKind.PLAIN});

///`file` is a file id the client fetches through the runner; never a URL.
class ImageProps {
  final String? caption;
  final String description;
  final String file;

  ImageProps({this.caption, required this.description, required this.file});

  factory ImageProps.fromJson(Map<String, dynamic> json) =>
      ImageProps(caption: json["caption"], description: json["description"], file: json["file"]);

  Map<String, dynamic> toJson() => {"caption": caption, "description": description, "file": file};
}

///One of the agent's links to a normal screen.
class LinkChipProps {
  final String label;

  LinkChipProps({required this.label});

  factory LinkChipProps.fromJson(Map<String, dynamic> json) => LinkChipProps(label: json["label"]);

  Map<String, dynamic> toJson() => {"label": label};
}

///Repeats the element named `template` once per item; inside it, `$item` points into
///that item.
class ListProps {
  final List<dynamic> items;
  final String template;

  ListProps({required this.items, required this.template});

  factory ListProps.fromJson(Map<String, dynamic> json) =>
      ListProps(items: List<dynamic>.from(json["items"].map((x) => x)), template: json["template"]);

  Map<String, dynamic> toJson() => {"items": List<dynamic>.from(items.map((x) => x)), "template": template};
}

///Leads with the avatar of `person` if given, else with the glyph of `app` if given. It
///sends `press`.
class ListRowProps {
  final String? app;
  final String? person;
  final String? subtitle;
  final String title;

  ListRowProps({this.app, this.person, this.subtitle, required this.title});

  factory ListRowProps.fromJson(Map<String, dynamic> json) =>
      ListRowProps(app: json["app"], person: json["person"], subtitle: json["subtitle"], title: json["title"]);

  Map<String, dynamic> toJson() => {"app": app, "person": person, "subtitle": subtitle, "title": title};
}

///One mail of a thread. `body` is sanitised HTML; remote images stay blocked until
///the user taps "Load images" on that mail. Its attachments are its children.
class MailProps {
  final String address;
  final String body;
  final bool? own;
  final String recipients;
  final String sender;
  final String time;

  MailProps({
    required this.address,
    required this.body,
    this.own,
    required this.recipients,
    required this.sender,
    required this.time,
  });

  factory MailProps.fromJson(Map<String, dynamic> json) => MailProps(
    address: json["address"],
    body: json["body"],
    own: json["own"],
    recipients: json["recipients"],
    sender: json["sender"],
    time: json["time"],
  );

  Map<String, dynamic> toJson() => {
    "address": address,
    "body": body,
    "own": own,
    "recipients": recipients,
    "sender": sender,
    "time": time,
  };
}

///`selected` marks the thread open beside the list on the desktop.
class MailRowProps {
  final bool? selected;
  final String sender;
  final String subject;
  final String time;
  final bool unread;

  MailRowProps({this.selected, required this.sender, required this.subject, required this.time, required this.unread});

  factory MailRowProps.fromJson(Map<String, dynamic> json) => MailRowProps(
    selected: json["selected"],
    sender: json["sender"],
    subject: json["subject"],
    time: json["time"],
    unread: json["unread"],
  );

  Map<String, dynamic> toJson() => {
    "selected": selected,
    "sender": sender,
    "subject": subject,
    "time": time,
    "unread": unread,
  };
}

///Picking an item writes its label to `value` and sends `change`.
class MenuProps {
  final List<MenuItem> items;
  final String value;

  MenuProps({required this.items, required this.value});

  factory MenuProps.fromJson(Map<String, dynamic> json) =>
      MenuProps(items: List<MenuItem>.from(json["items"].map((x) => MenuItem.fromJson(x))), value: json["value"]);

  Map<String, dynamic> toJson() => {"items": List<dynamic>.from(items.map((x) => x.toJson())), "value": value};
}

class MenuItem {
  final bool? destructive;
  final String icon;
  final String label;

  MenuItem({this.destructive, required this.icon, required this.label});

  factory MenuItem.fromJson(Map<String, dynamic> json) =>
      MenuItem(destructive: json["destructive"], icon: json["icon"], label: json["label"]);

  Map<String, dynamic> toJson() => {"destructive": destructive, "icon": icon, "label": label};
}

///"Open tasks: 7 of 12, 2 due this week"; `due` marks the detail as due.
class MetricProps {
  final String? detail;
  final bool? due;
  final String label;
  final String? of;
  final String value;

  MetricProps({this.detail, this.due, required this.label, this.of, required this.value});

  factory MetricProps.fromJson(Map<String, dynamic> json) =>
      MetricProps(detail: json["detail"], due: json["due"], label: json["label"], of: json["of"], value: json["value"]);

  Map<String, dynamic> toJson() => {"detail": detail, "due": due, "label": label, "of": of, "value": value};
}

///A month's grid. `month` is `2026-12`; `value` is the chosen ISO date and `today` the
///date edged as today. Its arrows send `previous` and `next`.
class MonthProps {
  final String month;
  final String? today;
  final String value;

  MonthProps({required this.month, this.today, required this.value});

  factory MonthProps.fromJson(Map<String, dynamic> json) =>
      MonthProps(month: json["month"], today: json["today"], value: json["value"]);

  Map<String, dynamic> toJson() => {"month": month, "today": today, "value": value};
}

class NoticeProps {
  final String text;
  final String title;
  final NoticeTone tone;

  NoticeProps({required this.text, required this.title, required this.tone});

  factory NoticeProps.fromJson(Map<String, dynamic> json) =>
      NoticeProps(text: json["text"], title: json["title"], tone: noticeToneValues.map[json["tone"]]!);

  Map<String, dynamic> toJson() => {"text": text, "title": title, "tone": noticeToneValues.reverse[tone]};
}

enum NoticeTone { ERROR, INFO, OFFLINE, WARNING }

final noticeToneValues = EnumValues({
  "Error": NoticeTone.ERROR,
  "Info": NoticeTone.INFO,
  "Offline": NoticeTone.OFFLINE,
  "Warning": NoticeTone.WARNING,
});

///A choice to add or remove, such as a widget in "Edit widgets"; the action sends
///`press`.
class OptionRowProps {
  final OptionRowAction action;
  final String actionLabel;
  final String app;
  final String subtitle;
  final String title;

  OptionRowProps({
    required this.action,
    required this.actionLabel,
    required this.app,
    required this.subtitle,
    required this.title,
  });

  factory OptionRowProps.fromJson(Map<String, dynamic> json) => OptionRowProps(
    action: optionRowActionValues.map[json["action"]]!,
    actionLabel: json["actionLabel"],
    app: json["app"],
    subtitle: json["subtitle"],
    title: json["title"],
  );

  Map<String, dynamic> toJson() => {
    "action": optionRowActionValues.reverse[action],
    "actionLabel": actionLabel,
    "app": app,
    "subtitle": subtitle,
    "title": title,
  };
}

enum OptionRowAction { ADD, REMOVE }

final optionRowActionValues = EnumValues({"Add": OptionRowAction.ADD, "Remove": OptionRowAction.REMOVE});

///Failed, it sends `retry`.
class OutboxStatusProps {
  final bool? failed;
  final String text;

  OutboxStatusProps({this.failed, required this.text});

  factory OutboxStatusProps.fromJson(Map<String, dynamic> json) =>
      OutboxStatusProps(failed: json["failed"], text: json["text"]);

  Map<String, dynamic> toJson() => {"failed": failed, "text": text};
}

///A spinner with a label, or with `fraction` (0 to 1) a bar under the label and its
///`detail` ("150 of 240 KB").
class ProgressProps {
  final String? detail;
  final double? fraction;
  final String label;

  ProgressProps({this.detail, this.fraction, required this.label});

  factory ProgressProps.fromJson(Map<String, dynamic> json) =>
      ProgressProps(detail: json["detail"], fraction: json["fraction"]?.toDouble(), label: json["label"]);

  Map<String, dynamic> toJson() => {"detail": detail, "fraction": fraction, "label": label};
}

class PromptProps {
  final String text;

  PromptProps({required this.text});

  factory PromptProps.fromJson(Map<String, dynamic> json) => PromptProps(text: json["text"]);

  Map<String, dynamic> toJson() => {"text": text};
}

///Collapsed behind `show_label` ("Show quoted text") until opened, then behind
///`hide_label`.
class QuotedTextProps {
  final String hideLabel;
  final String showLabel;
  final String text;

  QuotedTextProps({required this.hideLabel, required this.showLabel, required this.text});

  factory QuotedTextProps.fromJson(Map<String, dynamic> json) =>
      QuotedTextProps(hideLabel: json["hideLabel"], showLabel: json["showLabel"], text: json["text"]);

  Map<String, dynamic> toJson() => {"hideLabel": hideLabel, "showLabel": showLabel, "text": text};
}

///One choice of a group: the group's radios bind `value` to the same state path, and
///this one is on when that value equals `option`.
class RadioProps {
  final String label;
  final String option;
  final String value;

  RadioProps({required this.label, required this.option, required this.value});

  factory RadioProps.fromJson(Map<String, dynamic> json) =>
      RadioProps(label: json["label"], option: json["option"], value: json["value"]);

  Map<String, dynamic> toJson() => {"label": label, "option": option, "value": value};
}

///Chosen people as chips, then what is being typed, with `suggestions` for it below.
///Picking a suggestion adds it to `recipients` (bound with `$bindState`) and sends
///`change`.
class RecipientsFieldProps {
  final String label;
  final List<Person> recipients;
  final List<Person>? suggestions;
  final String value;

  RecipientsFieldProps({required this.label, required this.recipients, this.suggestions, required this.value});

  factory RecipientsFieldProps.fromJson(Map<String, dynamic> json) => RecipientsFieldProps(
    label: json["label"],
    recipients: List<Person>.from(json["recipients"].map((x) => Person.fromJson(x))),
    suggestions: json["suggestions"] == null
        ? []
        : List<Person>.from(json["suggestions"]!.map((x) => Person.fromJson(x))),
    value: json["value"],
  );

  Map<String, dynamic> toJson() => {
    "label": label,
    "recipients": List<dynamic>.from(recipients.map((x) => x.toJson())),
    "suggestions": suggestions == null ? [] : List<dynamic>.from(suggestions!.map((x) => x.toJson())),
    "value": value,
  };
}

class RowProps {
  final int? gap;

  RowProps({this.gap});

  factory RowProps.fromJson(Map<String, dynamic> json) => RowProps(gap: json["gap"]);

  Map<String, dynamic> toJson() => {"gap": gap};
}

class SearchFieldProps {
  final String placeholder;
  final String value;

  SearchFieldProps({required this.placeholder, required this.value});

  factory SearchFieldProps.fromJson(Map<String, dynamic> json) =>
      SearchFieldProps(placeholder: json["placeholder"], value: json["value"]);

  Map<String, dynamic> toJson() => {"placeholder": placeholder, "value": value};
}

///`action` labels a text action at the end ("Edit"), which sends `press`.
class SectionHeadingProps {
  final String? action;
  final String text;

  SectionHeadingProps({this.action, required this.text});

  factory SectionHeadingProps.fromJson(Map<String, dynamic> json) =>
      SectionHeadingProps(action: json["action"], text: json["text"]);

  Map<String, dynamic> toJson() => {"action": action, "text": text};
}

class SegmentedControlProps {
  final List<String> options;
  final String value;

  SegmentedControlProps({required this.options, required this.value});

  factory SegmentedControlProps.fromJson(Map<String, dynamic> json) =>
      SegmentedControlProps(options: List<String>.from(json["options"].map((x) => x)), value: json["value"]);

  Map<String, dynamic> toJson() => {"options": List<dynamic>.from(options.map((x) => x)), "value": value};
}

class SelectProps {
  final List<String> options;
  final String value;

  SelectProps({required this.options, required this.value});

  factory SelectProps.fromJson(Map<String, dynamic> json) =>
      SelectProps(options: List<String>.from(json["options"].map((x) => x)), value: json["value"]);

  Map<String, dynamic> toJson() => {"options": List<dynamic>.from(options.map((x) => x)), "value": value};
}

///A row of the desktop sidebar; `app` absent draws the Home row. It sends `press`.
class SidebarRowProps {
  final String? app;
  final Badge? badge;
  final String label;
  final bool? open;

  SidebarRowProps({this.app, this.badge, required this.label, this.open});

  factory SidebarRowProps.fromJson(Map<String, dynamic> json) => SidebarRowProps(
    app: json["app"],
    badge: badgeValues.map[json["badge"]],
    label: json["label"],
    open: json["open"],
  );

  Map<String, dynamic> toJson() => {"app": app, "badge": badgeValues.reverse[badge], "label": label, "open": open};
}

///Shows its value as a whole percentage of the range.
class SliderProps {
  final double max;
  final double min;
  final double value;

  SliderProps({required this.max, required this.min, required this.value});

  factory SliderProps.fromJson(Map<String, dynamic> json) =>
      SliderProps(max: json["max"]?.toDouble(), min: json["min"]?.toDouble(), value: json["value"]?.toDouble());

  Map<String, dynamic> toJson() => {"max": max, "min": min, "value": value};
}

///Numbered as the answer cites them, folded under `label` ("3 sources").
class SourcesProps {
  final String label;
  final List<Source> sources;

  SourcesProps({required this.label, required this.sources});

  factory SourcesProps.fromJson(Map<String, dynamic> json) =>
      SourcesProps(label: json["label"], sources: List<Source>.from(json["sources"].map((x) => Source.fromJson(x))));

  Map<String, dynamic> toJson() => {"label": label, "sources": List<dynamic>.from(sources.map((x) => x.toJson()))};
}

///`screen` is AIO's own screen the source opens.
class Source {
  final String app;
  final String screen;
  final String title;

  Source({required this.app, required this.screen, required this.title});

  factory Source.fromJson(Map<String, dynamic> json) =>
      Source(app: json["app"], screen: json["screen"], title: json["title"]);

  Map<String, dynamic> toJson() => {"app": app, "screen": screen, "title": title};
}

class StateDotProps {
  final Badge state;

  StateDotProps({required this.state});

  factory StateDotProps.fromJson(Map<String, dynamic> json) => StateDotProps(state: badgeValues.map[json["state"]]!);

  Map<String, dynamic> toJson() => {"state": badgeValues.reverse[state]};
}

///The agent's steps folded under one summary line; the steps are its children.
class StepsProps {
  final String summary;

  StepsProps({required this.summary});

  factory StepsProps.fromJson(Map<String, dynamic> json) => StepsProps(summary: json["summary"]);

  Map<String, dynamic> toJson() => {"summary": summary};
}

///Picking one writes it to `value` and sends `change`.
class SuggestionsProps {
  final String intro;
  final List<String> items;
  final String value;

  SuggestionsProps({required this.intro, required this.items, required this.value});

  factory SuggestionsProps.fromJson(Map<String, dynamic> json) => SuggestionsProps(
    intro: json["intro"],
    items: List<String>.from(json["items"].map((x) => x)),
    value: json["value"],
  );

  Map<String, dynamic> toJson() => {"intro": intro, "items": List<dynamic>.from(items.map((x) => x)), "value": value};
}

class SwitchProps {
  final String label;
  final bool value;

  SwitchProps({required this.label, required this.value});

  factory SwitchProps.fromJson(Map<String, dynamic> json) => SwitchProps(label: json["label"], value: json["value"]);

  Map<String, dynamic> toJson() => {"label": label, "value": value};
}

class TableProps {
  final List<String> columns;
  final List<List<String>> rows;

  TableProps({required this.columns, required this.rows});

  factory TableProps.fromJson(Map<String, dynamic> json) => TableProps(
    columns: List<String>.from(json["columns"].map((x) => x)),
    rows: List<List<String>>.from(json["rows"].map((x) => List<String>.from(x.map((x) => x)))),
  );

  Map<String, dynamic> toJson() => {
    "columns": List<dynamic>.from(columns.map((x) => x)),
    "rows": List<dynamic>.from(rows.map((x) => List<dynamic>.from(x.map((x) => x)))),
  };
}

class TabsProps {
  final List<String> tabs;
  final String value;

  TabsProps({required this.tabs, required this.value});

  factory TabsProps.fromJson(Map<String, dynamic> json) =>
      TabsProps(tabs: List<String>.from(json["tabs"].map((x) => x)), value: json["value"]);

  Map<String, dynamic> toJson() => {"tabs": List<dynamic>.from(tabs.map((x) => x)), "value": value};
}

class TextActionProps {
  final String label;
  final TextActionTone tone;

  TextActionProps({required this.label, required this.tone});

  factory TextActionProps.fromJson(Map<String, dynamic> json) =>
      TextActionProps(label: json["label"], tone: textActionToneValues.map[json["tone"]]!);

  Map<String, dynamic> toJson() => {"label": label, "tone": textActionToneValues.reverse[tone]};
}

enum TextActionTone { ACCENT, MUTED }

final textActionToneValues = EnumValues({"Accent": TextActionTone.ACCENT, "Muted": TextActionTone.MUTED});

///`help` shows under the field; `error` takes its place when present.
class TextFieldProps {
  final bool? disabled;
  final String? error;
  final String? help;
  final String label;
  final String? placeholder;

  ///Hides what is typed, for a password a connector asks for (SPEC 8.6).
  final bool? secret;
  final String value;

  TextFieldProps({
    this.disabled,
    this.error,
    this.help,
    required this.label,
    this.placeholder,
    this.secret,
    required this.value,
  });

  factory TextFieldProps.fromJson(Map<String, dynamic> json) => TextFieldProps(
    disabled: json["disabled"],
    error: json["error"],
    help: json["help"],
    label: json["label"],
    placeholder: json["placeholder"],
    secret: json["secret"],
    value: json["value"],
  );

  Map<String, dynamic> toJson() => {
    "disabled": disabled,
    "error": error,
    "help": help,
    "label": label,
    "placeholder": placeholder,
    "secret": secret,
    "value": value,
  };
}

///Plain text. `size` is a screen's own title line (a thread's subject),
///body text, or a note beside it ("4 mails").
class TextProps {
  final bool? muted;
  final TextSize? size;
  final String text;

  TextProps({this.muted, this.size, required this.text});

  factory TextProps.fromJson(Map<String, dynamic> json) =>
      TextProps(muted: json["muted"], size: textSizeValues.map[json["size"]], text: json["text"]);

  Map<String, dynamic> toJson() => {"muted": muted, "size": textSizeValues.reverse[size], "text": text};
}

enum TextSize { BODY, NOTE, TITLE }

final textSizeValues = EnumValues({"Body": TextSize.BODY, "Note": TextSize.NOTE, "Title": TextSize.TITLE});

///`action` labels a text action ("Undo"), which sends `press`.
class ToastProps {
  final String? action;
  final String text;

  ToastProps({this.action, required this.text});

  factory ToastProps.fromJson(Map<String, dynamic> json) => ToastProps(action: json["action"], text: json["text"]);

  Map<String, dynamic> toJson() => {"action": action, "text": text};
}

class TooltipProps {
  final String? shortcut;
  final String text;

  TooltipProps({this.shortcut, required this.text});

  factory TooltipProps.fromJson(Map<String, dynamic> json) =>
      TooltipProps(shortcut: json["shortcut"], text: json["text"]);

  Map<String, dynamic> toJson() => {"shortcut": shortcut, "text": text};
}

///A Home widget's face: app, a big value with its unit, and a line under it. It sends
///`press`.
class WidgetProps {
  final String app;
  final String? detail;
  final String title;
  final String unit;
  final String value;

  WidgetProps({required this.app, this.detail, required this.title, required this.unit, required this.value});

  factory WidgetProps.fromJson(Map<String, dynamic> json) => WidgetProps(
    app: json["app"],
    detail: json["detail"],
    title: json["title"],
    unit: json["unit"],
    value: json["value"],
  );

  Map<String, dynamic> toJson() => {"app": app, "detail": detail, "title": title, "unit": unit, "value": value};
}

class EnumValues<T> {
  Map<String, T> map;
  late Map<T, String> reverseMap;

  EnumValues(this.map);

  Map<T, String> get reverse {
    reverseMap = map.map((k, v) => MapEntry(v, k));
    return reverseMap;
  }
}
