//! Catalog 1: one props struct per component set of the approved Components page, plus
//! the layout elements. Interaction states (pressed, focused, typed, open) belong to the
//! client and are never props. A prop that is the content of a screen is `Bound`, so an
//! app may point it into the document's state; a prop that picks a look is literal.

mod actions;
mod agent;
mod basics;
mod content;
mod feedback;
mod inputs;
mod layout;
mod shell;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use actions::*;
pub use agent::*;
pub use basics::*;
pub use content::*;
pub use feedback::*;
pub use inputs::*;
pub use layout::*;
pub use shell::*;

pub const CATALOG_VERSION: u32 = 1;

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(tag = "type", content = "props")]
pub enum Component {
    // Layout
    Screen(ScreenProps),
    Column(ColumnProps),
    Row(RowProps),
    List(ListProps),
    Embed(EmbedProps),
    Text(TextProps),
    // Basics
    AppIcon(AppIconProps),
    StateDot(StateDotProps),
    Avatar(AvatarProps),
    Divider(DividerProps),
    // Actions
    Button(ButtonProps),
    IconButton(IconButtonProps),
    TextAction(TextActionProps),
    LinkChip(LinkChipProps),
    AskButton(AskButtonProps),
    // Inputs
    AskField(AskFieldProps),
    SearchField(SearchFieldProps),
    TextField(TextFieldProps),
    RecipientsField(RecipientsFieldProps),
    Composer(ComposerProps),
    Checkbox(CheckboxProps),
    Radio(RadioProps),
    Switch(SwitchProps),
    Select(SelectProps),
    SegmentedControl(SegmentedControlProps),
    Slider(SliderProps),
    DateTimeField(DateTimeFieldProps),
    Month(MonthProps),
    // Navigation and shell
    Header(HeaderProps),
    Breadcrumbs(BreadcrumbsProps),
    SidebarRow(SidebarRowProps),
    DrawerRow(DrawerRowProps),
    DrawerEdge(DrawerEdgeProps),
    SectionHeading(SectionHeadingProps),
    Greeting(GreetingProps),
    Tabs(TabsProps),
    // Content
    Widget(WidgetProps),
    AppTile(AppTileProps),
    MailRow(MailRowProps),
    ListRow(ListRowProps),
    OptionRow(OptionRowProps),
    Mail(MailProps),
    Attachment(AttachmentProps),
    QuotedText(QuotedTextProps),
    Card(CardProps),
    EventRow(EventRowProps),
    Metric(MetricProps),
    Details(DetailsProps),
    Table(TableProps),
    ChatMessage(ChatMessageProps),
    DaySeparator(DaySeparatorProps),
    Image(ImageProps),
    EmptyState(EmptyStateProps),
    LoadingRows(LoadingRowsProps),
    // Feedback and overlays
    Notice(NoticeProps),
    OutboxStatus(OutboxStatusProps),
    Toast(ToastProps),
    Progress(ProgressProps),
    Menu(MenuProps),
    Tooltip(TooltipProps),
    Dialog(DialogProps),
    // Agent
    Prompt(PromptProps),
    Answer(AnswerProps),
    AnswerCited(AnswerCitedProps),
    AgentStep(AgentStepProps),
    ConfirmCard(ConfirmCardProps),
    AgentHeader(AgentHeaderProps),
    ContextChip(ContextChipProps),
    Suggestions(SuggestionsProps),
    Thinking(ThinkingProps),
    Steps(StepsProps),
    Sources(SourcesProps),
    ChoiceReply(ChoiceReplyProps),
    AgentScreen(AgentScreenProps),
    AgentError(AgentErrorProps),
    AnswerActions(AnswerActionsProps),
    AgentSheet(AgentSheetProps),
    AgentPanel(AgentPanelProps),
}

/// The mark on an app or row that something waits: new items, or something due.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Badge {
    New,
    Due,
}

/// Someone shown by name, with an address when there is one.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

/// A label and its value, as in contact details or a confirm card's fields.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LabelledValue {
    pub label: String,
    pub value: String,
}
