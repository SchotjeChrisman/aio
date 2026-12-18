import '../../components/content/chat_message.dart';
import '../../components/content/day_separator.dart';
import '../../components/content/details.dart';
import '../../components/content/empty_state.dart';
import '../../components/content/image.dart';
import '../../components/content/loading_rows.dart';
import '../../components/content/metric.dart';
import '../../components/content/table.dart';
import '../../protocol/catalog.g.dart';
import '../specimen.dart';

const _theirMessage = 'Shall we take the northern road?';
const _myMessage = 'Yes, see you at eight.';

final contentFiguresSpecimens = [
  Specimen('Metric', [
    Variant('Plain', (_) => AioMetric(_metric(due: false))),
    Variant('Due', (_) => AioMetric(_metric(due: true))),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Details', [
    Variant(
      'Default',
      (_) => AioDetails(
        DetailsProps(
          rows: [
            LabelledValue(label: 'Mail', value: 'mara@lind.example'),
            LabelledValue(label: 'Phone', value: '+31 6 1234 5678'),
            LabelledValue(label: 'Birthday', value: '3 March'),
          ],
        ),
      ),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Table', [
    Variant(
      'Default',
      (_) => AioTable(
        TableProps(
          columns: ['Paid to', 'Date', 'Amount'],
          rows: [
            ['Rent Office', '1 Dec', '€ 1,250'],
            ['City Library', '28 Nov', '€ 4.50'],
          ],
        ),
      ),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Chat message', [
    Variant('Theirs, Sent', (_) => AioChatMessage(ChatMessageProps(text: _theirMessage, time: '08:55'))),
    for (final status in [MessageStatus.SENT, MessageStatus.READ, MessageStatus.WAITING, MessageStatus.FAILED])
      Variant(
        'Mine, ${messageStatusValues.reverse[status]}',
        (_) => AioChatMessage(ChatMessageProps(text: _myMessage, time: '08:57', mine: true, status: status)),
      ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Day separator', [
    Variant('Default', (_) => AioDaySeparator(DaySeparatorProps(text: 'Yesterday'))),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Image', [
    Variant('Plain', (_) => AioImage(ImageProps(file: 'harbour.jpg', description: 'Boats in the harbour'))),
    Variant(
      'Caption',
      (_) =>
          AioImage(ImageProps(file: 'harbour.jpg', description: 'Boats in the harbour', caption: 'Harbour, Saturday')),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Empty state', [
    Variant(
      'Default',
      (_) => AioEmptyState(EmptyStateProps(title: 'Nothing left in the inbox', text: 'New mail shows up here.')),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Loading rows', [Variant('Default', (_) => const AioLoadingRows())]),
];

MetricProps _metric({required bool due}) =>
    MetricProps(label: 'Open tasks', value: '7', of: 'of 12', detail: '2 due this week', due: due);
