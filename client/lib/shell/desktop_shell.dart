import 'package:flutter/widgets.dart';

import '../components/actions/text_action.dart';
import '../components/feedback/notice.dart';
import '../components/feedback/toast.dart';
import '../design/tokens.g.dart';
import '../link/runner_link.dart';
import '../outbox/outbox_panel.dart';
import '../protocol/catalog.g.dart';
import '../screen/screen_view.dart';
import '../session/client_session.dart';
import 'app_panes.dart';
import 'home_screen.dart';
import 'sidebar.dart';

const _toastWidth = 360.0;

/// Windows at least this wide show an open app as two panes (the approved desktop screens);
/// narrower ones show one screen at a time, as the phone does. The sidebar, list pane and a
/// reading pane of about 450 fit at this width.
const twoPaneMinWidth = 960.0;

/// The desktop: the sidebar, and beside it the open app, or Home. While the link is down
/// the last screens stay readable under a notice that they may be out of date.
class DesktopShell extends StatelessWidget {
  const DesktopShell({
    super.key,
    required this.session,
    required this.phase,
    required this.onRetry,
    required this.devicesPlace,
  });

  final ClientSession session;
  final LinkPhase phase;
  final VoidCallback onRetry;

  /// Draws the client's own Devices place.
  final WidgetBuilder devicesPlace;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: session,
      builder: (context, _) {
        final toast = session.toast;
        final staleQuestion = session.staleQuestion;
        return Row(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Sidebar(session: session),
            Expanded(
              child: Stack(
                children: [
                  Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      if (phase != LinkPhase.connected) _OfflineNotice(phase: phase, onRetry: onRetry),
                      OutboxPanel(
                        session: session,
                        isConnected: phase == LinkPhase.connected,
                        margin: const EdgeInsets.fromLTRB(AioSpace.s24, AioSpace.s12, AioSpace.s24, 0),
                      ),
                      Expanded(child: _openApp(context)),
                    ],
                  ),
                  if (toast != null)
                    Positioned(
                      bottom: AioSpace.s24,
                      left: 0,
                      right: 0,
                      child: Center(
                        child: SizedBox(width: _toastWidth, child: AioToast(ToastProps(text: toast))),
                      ),
                    ),
                  if (staleQuestion != null && phase == LinkPhase.connected)
                    Positioned.fill(child: StaleItemsQuestion(session: session, question: staleQuestion)),
                ],
              ),
            ),
          ],
        );
      },
    );
  }

  Widget _openApp(BuildContext context) {
    if (session.navigation.isOnDevices) return devicesPlace(context);
    final stack = session.navigation.openStack;
    if (stack.isEmpty) return const HomeScreen();
    if (MediaQuery.sizeOf(context).width >= twoPaneMinWidth) return AppPanes(session: session, stack: stack);
    return ScreenView(key: ValueKey(stack.last), session: session, screen: stack.last);
  }
}

class _OfflineNotice extends StatelessWidget {
  const _OfflineNotice({required this.phase, required this.onRetry});

  final LinkPhase phase;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(AioSpace.s24, AioSpace.s12, AioSpace.s24, 0),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AioSpace.s6,
      children: [
        AioNotice(
          NoticeProps(
            tone: NoticeTone.OFFLINE,
            title: 'Not connected',
            text: 'This is what AIO showed last; it may be out of date.',
          ),
        ),
        if (phase == LinkPhase.unreachable)
          AioTextAction(TextActionProps(label: 'Try again', tone: TextActionTone.ACCENT), onPress: onRetry),
      ],
    ),
  );
}
