import '../../components/actions/button.dart';
import '../../components/feedback/dialog.dart';
import '../../components/feedback/menu.dart';
import '../../components/feedback/notice.dart';
import '../../components/feedback/outbox_status.dart';
import '../../components/feedback/progress.dart';
import '../../components/feedback/toast.dart';
import '../../components/feedback/tooltip.dart';
import '../../protocol/catalog.g.dart';
import '../specimen.dart';

const _menuWidth = 220.0;
const _dialogText = 'The four mails go to the bin of Proton Mail and leave every device.';

final feedbackSpecimens = [
  Specimen(variantWidth: phoneRowWidth, 'Notice', [
    Variant(
      'Info',
      (_) => AioNotice(
        NoticeProps(
          tone: NoticeTone.INFO,
          title: 'Saved screen',
          text: 'Shown as it was at 09:41. It refreshes when AIO answers.',
        ),
      ),
    ),
    Variant(
      'Offline',
      (_) => AioNotice(
        NoticeProps(
          tone: NoticeTone.OFFLINE,
          title: 'No connection',
          text: 'Changes wait in the outbox and go out when AIO is back.',
        ),
      ),
    ),
    Variant(
      'Warning',
      (_) => AioNotice(
        NoticeProps(
          tone: NoticeTone.WARNING,
          title: 'Due today',
          text: 'Renew library books before the library closes.',
        ),
      ),
    ),
    Variant(
      'Error',
      (_) => AioNotice(
        NoticeProps(
          tone: NoticeTone.ERROR,
          title: 'Could not send',
          text: 'Proton Bridge did not answer. The mail is in the outbox.',
        ),
      ),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Outbox status', [
    Variant('Waiting', (_) => AioOutboxStatus(OutboxStatusProps(text: 'Waiting to send, 2 in the outbox'))),
    Variant(
      'Failed',
      (_) => AioOutboxStatus(OutboxStatusProps(text: 'Not sent: the address was refused', failed: true)),
    ),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Toast', [
    Variant('Plain', (_) => AioToast(ToastProps(text: 'Copied to the clipboard'))),
    Variant('With action', (_) => AioToast(ToastProps(text: 'Thread archived', action: 'Undo'))),
  ]),
  Specimen(variantWidth: phoneRowWidth, 'Progress', [
    Variant('Spinner', (_) => AioProgress(ProgressProps(label: 'Loading the inbox'))),
    Variant('Bar', (_) => AioProgress(ProgressProps(label: 'Menu.pdf', detail: '150 of 240 KB', fraction: 150 / 240))),
  ]),
  Specimen(variantWidth: _menuWidth, 'Menu', [
    Variant(
      'Default',
      (_) => AioMenu(
        MenuProps(
          value: '',
          items: [
            MenuItem(label: 'Reply', icon: 'reply'),
            MenuItem(label: 'Forward', icon: 'forward'),
            MenuItem(label: 'Archive', icon: 'archive'),
            MenuItem(label: 'Delete', icon: 'delete', destructive: true),
          ],
        ),
      ),
    ),
  ]),
  Specimen('Tooltip', [Variant('Default', (_) => AioTooltip(TooltipProps(text: 'Archive', shortcut: 'E')))]),
  Specimen(variantWidth: phoneRowWidth, 'Dialog', [
    for (final form in [DialogForm.SHEET, DialogForm.CENTRED])
      Variant(
        dialogFormValues.reverse[form]!,
        (_) => AioDialog(
          DialogProps(form: form, title: 'Delete this thread?', text: _dialogText),
          children: [
            AioButton(ButtonProps(kind: ButtonKind.SECONDARY, label: 'Cancel')),
            AioButton(ButtonProps(kind: ButtonKind.DESTRUCTIVE, label: 'Delete')),
          ],
        ),
      ),
  ]),
];
