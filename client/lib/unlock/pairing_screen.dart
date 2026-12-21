import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import '../components/actions/button.dart';
import '../components/content/card.dart';
import '../components/content/details.dart';
import '../components/feedback/notice.dart';
import '../components/feedback/progress.dart';
import '../components/inputs/text_field.dart';
import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../link/runner_connection.dart';
import '../link/server_settings.dart';
import '../protocol/catalog.g.dart';
import '../shell/link_screens.dart';
import 'fingerprint_text.dart';
import 'pairing_text.dart';
import 'unlock_api.dart';

/// A problem to show above the form, as a notice's title and text.
typedef _Problem = ({String title, String text});

/// The server reached with the typed code, waiting for the user to compare its fingerprint.
typedef _Reached = ({String server, String code, String fingerprint});

/// SPEC 3's first start: the user types the server's address and a pairing code, compares
/// the fingerprint of the server reached with the console's, and only then does this device
/// pair. Also how a second device pairs with a code from Add device.
class PairingScreen extends StatefulWidget {
  const PairingScreen({
    super.key,
    required this.pairing,
    required this.deviceName,
    required this.onPaired,
    this.onCancel,
  });

  final PairingApi pairing;
  final String deviceName;

  /// Keeps the address with the compared fingerprint and connects to it.
  final Future<void> Function(RunnerAddress address) onPaired;

  /// Back to the screen before; null on first start, when there is none.
  final VoidCallback? onCancel;

  @override
  State<PairingScreen> createState() => _PairingScreenState();
}

class _PairingScreenState extends State<PairingScreen> {
  var _server = '';
  var _code = '';
  String? _serverError;
  String? _codeError;
  _Problem? _problem;
  _Reached? _reached;
  var _isBusy = false;

  Future<void> _reach() async {
    final server = parseServer(_server);
    final code = parsePairingCode(_code);
    setState(() {
      _serverError = server == null ? 'Type the server, like aio.dev.internal or 100.64.0.7.' : null;
      _codeError = code == null ? 'A pairing code is 10 letters and digits.' : null;
      _problem = null;
    });
    if (server == null || code == null) return;
    setState(() => _isBusy = true);
    try {
      final fingerprint = await widget.pairing.serverFingerprint(hostOf(server));
      _show(reached: (server: server, code: code, fingerprint: fingerprint));
    } on UnlockServiceException catch (error) {
      _show(problem: _problemReaching(error));
    }
  }

  Future<void> _pair(_Reached reached) async {
    setState(() => _isBusy = true);
    try {
      await widget.pairing.pair(
        host: hostOf(reached.server),
        fingerprint: reached.fingerprint,
        code: reached.code,
        name: widget.deviceName,
      );
    } on UnlockServiceException catch (error) {
      if (!_isAlreadyPaired(error)) {
        _showPairingFailure(error);
        return;
      }
      // This device's certificate is in the list from an earlier pairing: keep going.
    }
    try {
      await widget.onPaired(RunnerAddress(server: reached.server, fingerprint: reached.fingerprint));
    } on PlatformException catch (error) {
      debugPrint('pairing: the secure store refused the address (${error.code})');
      _show(
        reached: reached,
        problem: (title: 'Could not keep the server', text: "This device's secure store refused it. Try again."),
      );
    }
  }

  void _showPairingFailure(UnlockServiceException error) {
    if (error is ServiceRefused && (error.status == _wrongCode || error.status == _codeGone)) {
      _show(
        codeError: error.status == _wrongCode
            ? 'That code is not right.'
            : 'That code ran out or was used. Make a new one.',
      );
      return;
    }
    _show(problem: _problemPairing(error));
  }

  void _show({_Reached? reached, _Problem? problem, String? codeError}) {
    if (!mounted) return;
    setState(() {
      _isBusy = false;
      _reached = reached;
      _problem = problem;
      _codeError = codeError;
    });
  }

  @override
  Widget build(BuildContext context) {
    final reached = _reached;
    return CentredColumn(
      children: [
        ?_problemNotice(),
        if (reached == null) ..._form() else _comparison(reached),
        if (_isBusy) AioProgress(ProgressProps(label: reached == null ? 'Reaching the server' : 'Pairing')),
      ],
    );
  }

  Widget? _problemNotice() {
    final problem = _problem;
    if (problem == null) return null;
    return AioNotice(NoticeProps(tone: NoticeTone.ERROR, title: problem.title, text: problem.text));
  }

  List<Widget> _form() {
    final onCancel = widget.onCancel;
    return [
      AioNotice(
        NoticeProps(
          tone: NoticeTone.INFO,
          title: 'Pair this device with AIO',
          text: 'Type the server and a pairing code: the code from the server console, or from Add device on a paired device.',
        ),
      ),
      AioTextField(
        TextFieldProps(label: 'Server', placeholder: 'aio.dev.internal', value: _server, error: _serverError),
        onChange: (typed) => _server = typed,
        onSubmit: _reach,
      ),
      AioTextField(
        TextFieldProps(label: 'Pairing code', placeholder: 'ABCDE23456', value: _code, error: _codeError),
        onChange: (typed) => _code = typed,
        onSubmit: _reach,
      ),
      Row(
        spacing: AioSpace.s8,
        children: [
          AioButton(
            ButtonProps(kind: ButtonKind.PRIMARY, label: 'Continue', disabled: _isBusy),
            onPress: _reach,
          ),
          if (onCancel != null)
            AioButton(
              ButtonProps(kind: ButtonKind.QUIET, label: 'Cancel'),
              onPress: onCancel,
            ),
        ],
      ),
    ];
  }

  Widget _comparison(_Reached reached) {
    final colours = AioTheme.of(context);
    return AioCard(
      CardProps(title: 'Is this your server?'),
      children: [
        Text(
          'Compare this fingerprint with the one on the server console or the paired device. Pair only if they are the same.',
          style: AioType.s14RegularParagraph.copyWith(color: colours.text),
        ),
        AioDetails(
          DetailsProps(
            rows: [LabelledValue(label: 'Server', value: reached.server)],
          ),
        ),
        FingerprintText(label: 'Server fingerprint', fingerprint: reached.fingerprint),
        Padding(
          padding: const EdgeInsets.only(top: AioSpace.s8, bottom: AioSpace.s6),
          child: Row(
            spacing: AioSpace.s8,
            children: [
              AioButton(
                ButtonProps(kind: ButtonKind.PRIMARY, label: 'They match, pair', disabled: _isBusy),
                onPress: () => _pair(reached),
              ),
              AioButton(
                ButtonProps(kind: ButtonKind.QUIET, label: 'Back', disabled: _isBusy),
                onPress: () => _show(),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

const _wrongCode = 403;
const _alreadyPaired = 409;
const _codeGone = 410;
const _badName = 400;

bool _isAlreadyPaired(UnlockServiceException error) => error is ServiceRefused && error.status == _alreadyPaired;

_Problem _problemReaching(UnlockServiceException error) => switch (error) {
  ServiceUnreachable() => (
    title: 'No pairing code is open there',
    text: 'Check the server. It takes a new device only while a pairing code is valid; make a new code if it ran out.',
  ),
  _ => (title: 'The server did not answer as AIO does', text: 'Check the server and try again.'),
};

_Problem _problemPairing(UnlockServiceException error) => switch (error) {
  ServiceRefused(status: _badName) => (
    title: "The server did not take this device's name",
    text: 'Rename this device to at most 64 plain characters and try again.',
  ),
  ServiceUnreachable() => (
    title: 'The pairing code closed',
    text: 'It ran out or another device used it. Make a new code and start again.',
  ),
  WrongServer() => (
    title: 'The server changed',
    text: 'It showed another certificate than the one compared. Start again.',
  ),
  _ => (title: 'Pairing failed', text: 'The server did not pair this device. Try again.'),
};
