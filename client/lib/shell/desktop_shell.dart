import 'package:flutter/widgets.dart';

import '../components/actions/text_action.dart';
import '../components/content/empty_state.dart';
import '../components/feedback/notice.dart';
import '../components/feedback/toast.dart';
import '../components/shell/header.dart';
import '../design/tokens.g.dart';
import '../link/runner_link.dart';
import '../protocol/catalog.g.dart';
import '../screen/screen_view.dart';
import '../session/client_session.dart';
import 'sidebar.dart';

const _toastWidth = 360.0;

/// The desktop: the sidebar, and beside it the open screen, or Home. While the link is down
/// the last screens stay readable under a notice that they may be out of date.
class DesktopShell extends StatelessWidget {
  const DesktopShell({super.key, required this.session, required this.phase, required this.onRetry});

  final ClientSession session;
  final LinkPhase phase;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: session,
      builder: (context, _) {
        final openScreen = session.navigation.openScreen;
        final toast = session.toast;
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
                      Expanded(
                        child: openScreen == null
                            ? const HomeScreen()
                            : ScreenView(key: ValueKey(openScreen), session: session, screen: openScreen),
                      ),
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
                ],
              ),
            ),
          ],
        );
      },
    );
  }
}

/// Home in milestone 1: no home app runs yet.
class HomeScreen extends StatelessWidget {
  const HomeScreen({super.key});

  @override
  Widget build(BuildContext context) => Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: [
      AioHeader(HeaderProps(place: HeaderPlace.DESKTOP, title: 'Home')),
      Expanded(
        child: Center(
          child: AioEmptyState(
            EmptyStateProps(title: 'No home app runs yet', text: 'Open an app from the sidebar.'),
          ),
        ),
      ),
    ],
  );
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
