/// What the client draws instead of the app while it has no link to show: connecting,
/// unreachable, and a runner that needs a newer client. Pairing and the locked screen are
/// in unlock/.
library;

import 'package:flutter/widgets.dart';

import '../components/actions/button.dart';
import '../components/actions/text_action.dart';
import '../components/content/empty_state.dart';
import '../components/feedback/notice.dart';
import '../components/feedback/progress.dart';
import '../design/tokens.g.dart';
import '../protocol/catalog.g.dart';

const _columnWidth = 520.0;

class ConnectingScreen extends StatelessWidget {
  const ConnectingScreen({super.key, this.unlockWarning});

  /// What the unlock service said when this device unlocked AIO, such as "runner not ready".
  final String? unlockWarning;

  @override
  Widget build(BuildContext context) {
    final warning = unlockWarning;
    return CentredColumn(
      children: [
        if (warning != null)
          AioNotice(
            NoticeProps(
              tone: NoticeTone.WARNING,
              title: 'AIO is unlocked but not ready yet',
              text: 'Its apps are still starting ($warning). This device keeps trying.',
            ),
          ),
        AioProgress(ProgressProps(label: 'Connecting to AIO')),
      ],
    );
  }
}

class UnreachableScreen extends StatelessWidget {
  const UnreachableScreen({super.key, required this.onRetry, required this.onChangeServer});

  final VoidCallback onRetry;
  final VoidCallback onChangeServer;

  @override
  Widget build(BuildContext context) => CentredColumn(
    children: [
      AioNotice(
        NoticeProps(
          tone: NoticeTone.ERROR,
          title: 'AIO cannot be reached',
          text: 'It may be locked, or this device off the network. AIO keeps trying by itself.',
        ),
      ),
      Align(
        alignment: Alignment.centerLeft,
        child: AioButton(ButtonProps(kind: ButtonKind.PRIMARY, label: 'Try again'), onPress: onRetry),
      ),
      _ChangeServerAction(onPress: onChangeServer),
    ],
  );
}

/// The runner speaks another protocol major (`welcome.refused`).
class UpdateScreen extends StatelessWidget {
  const UpdateScreen({super.key});

  @override
  Widget build(BuildContext context) => CentredColumn(
    children: [
      AioEmptyState(
        EmptyStateProps(title: 'Update AIO', text: 'The server runs a newer AIO than this device. Install the update.'),
      ),
    ],
  );
}

class _ChangeServerAction extends StatelessWidget {
  const _ChangeServerAction({required this.onPress});

  final VoidCallback onPress;

  @override
  Widget build(BuildContext context) => Align(
    alignment: Alignment.centerLeft,
    child: AioTextAction(TextActionProps(label: 'Change server', tone: TextActionTone.ACCENT), onPress: onPress),
  );
}

/// The column every screen without a link draws in: narrow, centred, scrolling when tall.
class CentredColumn extends StatelessWidget {
  const CentredColumn({super.key, required this.children});

  final List<Widget> children;

  @override
  Widget build(BuildContext context) => Center(
    child: SingleChildScrollView(
      padding: const EdgeInsets.all(AioSpace.s24),
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: _columnWidth),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          spacing: AioSpace.s16,
          children: children,
        ),
      ),
    ),
  );
}
