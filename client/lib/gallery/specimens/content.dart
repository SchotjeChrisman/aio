import '../../components/content/app_tile.dart';
import '../../components/content/attachment.dart';
import '../../components/content/card.dart';
import '../../components/content/event_row.dart';
import '../../components/content/list_row.dart';
import '../../components/content/mail.dart';
import '../../components/content/mail_row.dart';
import '../../components/content/option_row.dart';
import '../../components/content/quoted_text.dart';
import '../../components/content/widget.dart';
import '../../protocol/catalog.g.dart';
import '../specimen.dart';

const _widgetWidth = 160.0;
const _appTileWidth = 72.0;

final _menu = AttachmentProps(name: 'Menu.pdf', size: '240 KB');
final _dentist = EventRowProps(time: '14:00', title: 'Dentist', place: 'Main Street 4', free: false);
final _dinner = EventRowProps(time: '20:00', title: 'Dinner with Mara, Tom, Jonas', place: 'Harbour', free: true);
final _quote = QuotedTextProps(
  showLabel: 'Show quoted text',
  hideLabel: 'Hide quoted text',
  text: 'On Monday, Mara Lind wrote: Hi, shall we have dinner on Friday? I found a place near the harbour.',
);

final contentSpecimens = [
  Specimen(variantWidth: _widgetWidth, 'Widget', [
    Variant(
      'Mail',
      (_) => AioWidget(
        WidgetProps(app: 'Mail', title: 'Mail', value: '3', unit: 'unread', detail: 'Mara Lind: Dinner on Friday?'),
      ),
    ),
    Variant(
      'Calendar',
      (_) => AioWidget(
        WidgetProps(app: 'Calendar', title: 'Calendar', value: '14:00', unit: 'today', detail: 'Dentist, 30 minutes'),
      ),
    ),
  ]),
  Specimen(variantWidth: _appTileWidth, 'App tile', [
    Variant('None', (_) => AioAppTile(AppTileProps(app: 'Notes', label: 'Notes'))),
    Variant('New', (_) => AioAppTile(AppTileProps(app: 'Mail', label: 'Mail', badge: Badge.NEW))),
    Variant('Due', (_) => AioAppTile(AppTileProps(app: 'Tasks', label: 'Tasks', badge: Badge.DUE))),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Mail row', [
    Variant(
      'Unread',
      (_) => AioMailRow(MailRowProps(sender: 'Mara Lind', subject: 'Dinner on Friday?', time: '09:41', unread: true)),
    ),
    Variant(
      'Read',
      (_) => AioMailRow(MailRowProps(sender: 'Jonas', subject: 'Photos from the weekend', time: 'Sun', unread: false)),
    ),
    Variant(
      'Selected',
      (_) => AioMailRow(
        MailRowProps(sender: 'Mara Lind', subject: 'Dinner on Friday?', time: '09:41', unread: true, selected: true),
      ),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'List row', [
    Variant(
      'Avatar',
      (_) => AioListRow(ListRowProps(title: 'Tom Becker', subtitle: 'tom@becker.example', person: 'Tom Becker')),
    ),
    Variant('Icon', (_) => AioListRow(ListRowProps(title: 'Tom Becker', subtitle: 'tom@becker.example', app: 'Files'))),
    Variant('None', (_) => AioListRow(ListRowProps(title: 'Tom Becker', subtitle: 'tom@becker.example'))),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Option row', [
    Variant(
      'Remove',
      (_) => AioOptionRow(
        OptionRowProps(
          app: 'Mail',
          title: 'Unread count',
          subtitle: 'Mail',
          action: OptionRowAction.REMOVE,
          actionLabel: 'Remove',
        ),
      ),
    ),
    Variant(
      'Add',
      (_) => AioOptionRow(
        OptionRowProps(
          app: 'Mail',
          title: 'Latest message',
          subtitle: 'Mail',
          action: OptionRowAction.ADD,
          actionLabel: 'Add',
        ),
      ),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Mail', [
    Variant(
      'Other',
      (_) => AioMail(
        MailProps(
          sender: 'Mara Lind',
          address: 'mara@lind.example',
          recipients: 'to all',
          time: '10:12',
          body: '20:00 it is. I will book a table for four. The menu is attached.',
        ),
        children: [AioAttachment(_menu)],
      ),
    ),
    Variant(
      'Own',
      (_) => AioMail(
        MailProps(
          sender: 'You',
          address: '',
          recipients: 'to all',
          time: '10:05',
          body: '20:00 works for me. Shall I bring the photos from the weekend?',
          own: true,
        ),
      ),
    ),
  ]),
  Specimen('Attachment', [Variant('Default', (_) => AioAttachment(_menu))]),
  Specimen(variantWidth: phoneRowWidth, 'Quoted text', [
    Variant('Closed', (_) => AioQuotedText(_quote)),
    Variant('Open', (_) => AioQuotedText(_quote, initiallyOpen: true)),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Card', [
    Variant(
      'Default',
      (_) => AioCard(
        CardProps(title: 'Friday 18 December', note: '2 events'),
        children: [AioEventRow(_dentist), AioEventRow(_dinner)],
      ),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Event row', [
    Variant('Busy', (_) => AioEventRow(_dentist)),
    Variant('Free', (_) => AioEventRow(_dinner)),
  ]),
];
