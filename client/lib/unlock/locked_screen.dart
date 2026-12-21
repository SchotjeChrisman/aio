import 'package:flutter/widgets.dart';

import '../components/actions/button.dart';
import '../components/content/card.dart';
import '../components/content/table.dart';
import '../components/feedback/notice.dart';
import '../components/feedback/progress.dart';
import '../components/inputs/text_field.dart';
import '../components/shell/section_heading.dart';
import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../protocol/catalog.g.dart';
import '../shell/link_screens.dart';
import 'local_time.dart';
import 'unlock_api.dart';

/// AIO is locked: the client's own passphrase prompt (never one from a screen document, SPEC
/// 2), the failed attempts while locked, and the server's free-space warning.
class LockedScreen extends StatefulWidget {
  const LockedScreen({
    super.key,
    required this.api,
    required this.state,
    required this.onUnlocked,
    required this.onCheckAgain,
  });

  final UnlockApi api;

  /// What the service said last; null before its first answer.
  final UnlockState? state;

  /// This device unlocked AIO, with the service's warning if it gave one.
  final void Function(String? warning) onUnlocked;

  /// Asks the service for its state now, so a new failed attempt shows at once.
  final VoidCallback onCheckAgain;

  @override
  State<LockedScreen> createState() => _LockedScreenState();
}

class _LockedScreenState extends State<LockedScreen> {
  var _passphrase = '';
  String? _fieldError;
  NoticeProps? _outcome;
  var _isUnlocking = false;

  Future<void> _unlock() async {
    final passphrase = _passphrase;
    if (passphrase.isEmpty) {
      setState(() => _fieldError = 'Type the passphrase.');
      return;
    }
    setState(() {
      _passphrase = '';
      _fieldError = null;
      _outcome = null;
      _isUnlocking = true;
    });
    UnlockOutcome outcome;
    try {
      outcome = await widget.api.unlock(passphrase);
    } on UnlockServiceException catch (error) {
      debugPrint('locked screen: unlock did not reach the service ($error)');
      _finish(
        NoticeProps(
          tone: NoticeTone.ERROR,
          title: 'The unlock service did not answer',
          text: 'Check that this device is on the network and try again.',
        ),
      );
      return;
    }
    if (outcome is Unlocked) {
      widget.onUnlocked(outcome.warning);
      return;
    }
    _finish(_noticeFor(outcome));
    widget.onCheckAgain();
  }

  void _finish(NoticeProps outcome) {
    if (!mounted) return;
    setState(() {
      _isUnlocking = false;
      _outcome = outcome;
    });
  }

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final state = widget.state;
    final outcome = _outcome;
    final warning = state?.warning;
    final isOtherDeviceUnlocking = !_isUnlocking && state?.state == UnlockPhase.unlocking;
    final failedAttempts = state?.failedAttempts ?? const [];
    return CentredColumn(
      children: [
        if (warning != null)
          AioNotice(
            NoticeProps(tone: NoticeTone.WARNING, title: 'The server is running out of disk space', text: warning),
          ),
        ?outcome == null ? null : AioNotice(outcome),
        AioCard(
          CardProps(title: 'AIO is locked'),
          children: [
            Text(
              "Type the passphrase to open AIO's encrypted volume. It goes only to the server's unlock service.",
              style: AioType.s14RegularParagraph.copyWith(color: colours.text),
            ),
            Padding(
              padding: const EdgeInsets.only(top: AioSpace.s6),
              child: AioTextField(
                TextFieldProps(
                  label: 'Passphrase',
                  value: _passphrase,
                  error: _fieldError,
                  disabled: _isUnlocking || isOtherDeviceUnlocking,
                ),
                isSecret: true,
                onChange: (typed) => _passphrase = typed,
                onSubmit: _unlock,
              ),
            ),
            Padding(
              padding: const EdgeInsets.only(top: AioSpace.s8, bottom: AioSpace.s6),
              child: Align(
                alignment: Alignment.centerLeft,
                child: AioButton(
                  ButtonProps(
                    kind: ButtonKind.PRIMARY,
                    label: 'Unlock',
                    icon: 'locked',
                    disabled: _isUnlocking || isOtherDeviceUnlocking,
                  ),
                  onPress: _unlock,
                ),
              ),
            ),
          ],
        ),
        if (_isUnlocking)
          AioProgress(
            ProgressProps(
              label: 'Unlocking AIO',
              detail: 'Opening the volume and starting the apps can take up to two minutes.',
            ),
          ),
        if (isOtherDeviceUnlocking) AioProgress(ProgressProps(label: 'Another device is unlocking AIO')),
        if (failedAttempts.isNotEmpty) ...[
          AioSectionHeading(SectionHeadingProps(text: 'Wrong passphrases while locked')),
          AioTable(
            TableProps(
              columns: ['Device', 'When'],
              rows: [
                for (final attempt in failedAttempts) [attempt.device, localDateTime(attempt.at)],
              ],
            ),
          ),
        ],
      ],
    );
  }
}

NoticeProps _noticeFor(UnlockOutcome outcome) => switch (outcome) {
  WrongPassphrase(:final nextTryIn) => NoticeProps(
    tone: NoticeTone.ERROR,
    title: 'Wrong passphrase',
    text: 'The next try is accepted in ${_wait(nextTryIn)}.',
  ),
  MustWait(:final nextTryIn) => NoticeProps(
    tone: NoticeTone.WARNING,
    title: 'Wait before the next try',
    text: 'After a wrong passphrase the server waits longer each time. Try again in ${_wait(nextTryIn)}.',
  ),
  AlreadyUnlocking() => NoticeProps(
    tone: NoticeTone.INFO,
    title: 'Another device is unlocking AIO',
    text: 'This device connects once AIO is open.',
  ),
  UnlockFailed(:final reason) => NoticeProps(tone: NoticeTone.ERROR, title: 'AIO could not be unlocked', text: reason),
  Unlocked() => throw ArgumentError('an unlock that worked has no notice'),
};

/// [wait] rounded up to whole seconds, or whole minutes from a minute on.
String _wait(Duration wait) {
  final seconds = (wait.inMilliseconds / Duration.millisecondsPerSecond).ceil();
  if (seconds < Duration.secondsPerMinute) return seconds == 1 ? '1 second' : '$seconds seconds';
  final minutes = (seconds / Duration.secondsPerMinute).ceil();
  return minutes == 1 ? '1 minute' : '$minutes minutes';
}
