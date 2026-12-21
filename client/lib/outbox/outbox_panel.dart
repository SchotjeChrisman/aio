import 'package:flutter/widgets.dart';

import '../components/actions/button.dart';
import '../components/actions/text_action.dart';
import '../components/feedback/dialog.dart';
import '../components/feedback/outbox_status.dart';
import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../protocol/catalog.g.dart';
import '../session/client_session.dart';
import 'outbox_age.dart';
import 'outbox_item.dart';

const _dialogWidth = 400.0;
const _scrimOpacity = 0.7;

/// One line per outbox item the user should know about: those waiting while AIO is out of
/// reach, stale ones held for the user's yes, and those the runner was unsure of (SPEC 7.2,
/// 7.3). While connected a fresh item is on its way, and its screen says so itself.
class OutboxPanel extends StatelessWidget {
  const OutboxPanel({super.key, required this.session, required this.isConnected, this.margin = EdgeInsets.zero});

  final ClientSession session;
  final bool isConnected;

  /// Around the panel when it shows; nothing takes space while it is empty.
  final EdgeInsets margin;

  @override
  Widget build(BuildContext context) {
    final now = session.now();
    final held = {for (final item in session.outbox.held(now)) item.id};
    final shown = [
      for (final item in session.outbox.items)
        if (item.state == OutboxState.unknown || held.contains(item.id) || !isConnected) item,
    ];
    if (shown.isEmpty) return const SizedBox.shrink();
    final colours = AioTheme.of(context);
    return Container(
      margin: margin,
      padding: const EdgeInsets.symmetric(horizontal: AioSpace.s12, vertical: AioSpace.s8),
      decoration: BoxDecoration(
        color: colours.surface,
        borderRadius: BorderRadius.circular(AioRadius.s10),
        border: Border.all(color: colours.line),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: AioSpace.s6,
        children: [for (final item in shown) _line(item, isHeld: held.contains(item.id) && isConnected, now: now)],
      ),
    );
  }

  Widget _line(OutboxItem item, {required bool isHeld, required DateTime now}) {
    final title = session.appTitleOf(item);
    final isUnsure = item.state == OutboxState.unknown;
    final status = isUnsure ? 'unsure if sent' : waitingText(item.madeAt, now);
    return Row(
      spacing: AioSpace.s12,
      children: [
        Expanded(child: AioOutboxStatus(OutboxStatusProps(text: '$title: $status'))),
        if (isHeld) _action('Send now', () => session.sendNow(item.id)),
        if (isUnsure) ...[
          _action('Check', () => session.checkItem(item.id)),
          _action('Send again', () => session.sendAgain(item.id)),
          _action('Dismiss', () => session.dismissItem(item.id), tone: TextActionTone.MUTED),
        ],
      ],
    );
  }

  Widget _action(String label, VoidCallback onPress, {TextActionTone tone = TextActionTone.ACCENT}) => AioTextAction(
    TextActionProps(label: label, tone: tone),
    onPress: onPress,
  );
}

/// "Send 3 waiting items from yesterday?", asked once before anything older than a day goes
/// out (SPEC 7.3), centred over a scrim.
class StaleItemsQuestion extends StatelessWidget {
  const StaleItemsQuestion({super.key, required this.session, required this.question});

  final ClientSession session;
  final String question;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return ColoredBox(
      color: colours.background.withValues(alpha: _scrimOpacity),
      child: Center(
        child: SizedBox(
          width: _dialogWidth,
          child: AioDialog(
            DialogProps(
              form: DialogForm.CENTRED,
              title: question,
              text: 'They waited while AIO was out of reach. Not now keeps them in the outbox.',
            ),
            children: [
              AioButton(
                ButtonProps(kind: ButtonKind.QUIET, label: 'Not now'),
                onPress: () => session.answerStaleQuestion(send: false),
              ),
              AioButton(
                ButtonProps(kind: ButtonKind.PRIMARY, label: 'Send'),
                onPress: () => session.answerStaleQuestion(send: true),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
