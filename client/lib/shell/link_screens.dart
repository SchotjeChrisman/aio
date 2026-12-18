/// What the client draws instead of the app while it has no link to show: connecting,
/// unreachable, first run with the runner's address typed in, and a runner that needs a
/// newer client.
library;

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import '../components/actions/button.dart';
import '../components/actions/text_action.dart';
import '../components/content/card.dart';
import '../components/content/details.dart';
import '../components/content/empty_state.dart';
import '../components/feedback/notice.dart';
import '../components/feedback/progress.dart';
import '../components/inputs/text_field.dart';
import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../link/runner_connection.dart';
import '../link/server_settings.dart';
import '../protocol/catalog.g.dart';

const _columnWidth = 520.0;

class ConnectingScreen extends StatelessWidget {
  const ConnectingScreen({super.key});

  @override
  Widget build(BuildContext context) => _Centred(children: [AioProgress(ProgressProps(label: 'Connecting to AIO'))]);
}

class UnreachableScreen extends StatelessWidget {
  const UnreachableScreen({super.key, required this.onRetry, required this.onChangeServer});

  final VoidCallback onRetry;
  final VoidCallback onChangeServer;

  @override
  Widget build(BuildContext context) => _Centred(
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
  Widget build(BuildContext context) => _Centred(
    children: [
      AioEmptyState(
        EmptyStateProps(title: 'Update AIO', text: 'The server runs a newer AIO than this device. Install the update.'),
      ),
    ],
  );
}

/// First run, once the runner's address is known: this device's fingerprint and the command
/// that lets it into the dev runner, while the link keeps trying in the background.
class SetupScreen extends StatelessWidget {
  const SetupScreen({
    super.key,
    required this.fingerprint,
    required this.deviceName,
    required this.server,
    required this.onChangeServer,
  });

  final String fingerprint;
  final String deviceName;

  /// The runner's host:port the link keeps trying.
  final String server;
  final VoidCallback onChangeServer;

  String get addDeviceCommand => 'dev/add-device.sh $deviceName $fingerprint';

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final textStyle = AioType.s14RegularParagraph.copyWith(color: colours.text);
    return _Centred(
      children: [
        AioCard(
          CardProps(title: 'Add this device to AIO'),
          children: [
            AioDetails(DetailsProps(rows: [LabelledValue(label: 'Fingerprint', value: fingerprint)])),
            Align(
              alignment: Alignment.centerLeft,
              child: AioButton(
                ButtonProps(kind: ButtonKind.SECONDARY, label: 'Copy', icon: 'copy'),
                onPress: () => Clipboard.setData(ClipboardData(text: fingerprint)),
              ),
            ),
            Text('To let it into the dev runner, run this in the AIO repository:', style: textStyle),
            Text(addDeviceCommand, style: AioType.s12Regular.copyWith(color: colours.muted)),
            Align(
              alignment: Alignment.centerLeft,
              child: AioButton(
                ButtonProps(kind: ButtonKind.SECONDARY, label: 'Copy command', icon: 'copy'),
                onPress: () => Clipboard.setData(ClipboardData(text: addDeviceCommand)),
              ),
            ),
          ],
        ),
        AioProgress(ProgressProps(label: 'Waiting for AIO at $server to let this device in')),
        _ChangeServerAction(onPress: onChangeServer),
      ],
    );
  }
}

/// The runner's address and its certificate's fingerprint, typed on first start or changed
/// while not connected.
class ServerSettingsScreen extends StatefulWidget {
  const ServerSettingsScreen({super.key, this.current, required this.onSave, this.onCancel});

  /// The address in use, to start from when changing it.
  final RunnerAddress? current;

  /// Keeps the address and connects to it.
  final Future<void> Function(RunnerAddress address) onSave;

  /// Back to the screen before; null on first start, when there is none.
  final VoidCallback? onCancel;

  @override
  State<ServerSettingsScreen> createState() => _ServerSettingsScreenState();
}

class _ServerSettingsScreenState extends State<ServerSettingsScreen> {
  late var _server = widget.current?.server ?? '';
  late var _fingerprint = widget.current?.fingerprint ?? '';
  String? _serverError;
  String? _fingerprintError;
  var _couldNotSave = false;

  Future<void> _save() async {
    final server = parseServer(_server);
    final fingerprint = parseFingerprint(_fingerprint);
    setState(() {
      _serverError = server == null ? 'Type a host and port, like aio.dev.internal:8443.' : null;
      _fingerprintError = fingerprint == null ? 'A fingerprint is 64 hex characters.' : null;
      _couldNotSave = false;
    });
    if (server == null || fingerprint == null) return;
    try {
      await widget.onSave(RunnerAddress(server: server, fingerprint: fingerprint));
    } on PlatformException catch (error) {
      debugPrint('server settings: the secure store refused them (${error.code})');
      if (mounted) setState(() => _couldNotSave = true);
    }
  }

  @override
  Widget build(BuildContext context) {
    final onCancel = widget.onCancel;
    return _Centred(
      children: [
        AioNotice(
          NoticeProps(
            tone: NoticeTone.INFO,
            title: 'Connect to AIO',
            text: "dev/run.sh prints the runner's address and certificate fingerprint when it starts.",
          ),
        ),
        AioTextField(
          TextFieldProps(
            label: 'Server',
            placeholder: 'aio.dev.internal:8443',
            value: _server,
            error: _serverError,
          ),
          onChange: (typed) => _server = typed,
          onSubmit: _save,
        ),
        AioTextField(
          TextFieldProps(
            label: 'Server fingerprint',
            placeholder: 'SHA-256 of the runner certificate',
            value: _fingerprint,
            error: _fingerprintError,
          ),
          onChange: (typed) => _fingerprint = typed,
          onSubmit: _save,
        ),
        if (_couldNotSave)
          AioNotice(
            NoticeProps(
              tone: NoticeTone.ERROR,
              title: 'Could not keep these settings',
              text: "This device's secure store refused them. Try again.",
            ),
          ),
        Row(
          spacing: AioSpace.s8,
          children: [
            AioButton(ButtonProps(kind: ButtonKind.PRIMARY, label: 'Connect'), onPress: _save),
            if (onCancel != null) AioButton(ButtonProps(kind: ButtonKind.QUIET, label: 'Cancel'), onPress: onCancel),
          ],
        ),
      ],
    );
  }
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

class _Centred extends StatelessWidget {
  const _Centred({required this.children});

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
