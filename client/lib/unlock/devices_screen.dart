import 'dart:async';

import 'package:flutter/widgets.dart';

import '../components/actions/button.dart';
import '../components/actions/text_action.dart';
import '../components/content/option_row.dart';
import '../components/feedback/dialog.dart';
import '../components/feedback/notice.dart';
import '../components/feedback/progress.dart';
import '../components/shell/header.dart';
import '../components/shell/section_heading.dart';
import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../link/runner_connection.dart';
import '../protocol/catalog.g.dart';
import 'add_device_panel.dart';
import 'local_time.dart';
import 'pairing_text.dart';
import 'unlock_api.dart';

const _columnWidth = 560.0;
const _dialogWidth = 400.0;
const _scrimOpacity = 0.7;

/// The glyph beside each device; the set has none for a device, and pairing is a matter of
/// keeping AIO safe.
const _deviceGlyph = 'Security';

/// The desktop's Devices place: the paired devices with Remove, and Add device. It talks to
/// the unlock service directly, never through the runner (SPEC 2).
class DevicesScreen extends StatefulWidget {
  const DevicesScreen({super.key, required this.api, required this.address, required this.ownFingerprint});

  final UnlockApi api;
  final RunnerAddress address;

  /// This device's fingerprint, to mark it in the list.
  final String ownFingerprint;

  @override
  State<DevicesScreen> createState() => _DevicesScreenState();
}

class _DevicesScreenState extends State<DevicesScreen> {
  List<PairedDevice>? _devices;
  var _couldNotLoad = false;
  var _isAdding = false;
  PairedDevice? _removing;
  var _couldNotRemove = false;

  @override
  void initState() {
    super.initState();
    unawaited(_load());
  }

  Future<void> _load() async {
    setState(() => _couldNotLoad = false);
    try {
      final devices = await widget.api.devices();
      if (mounted) setState(() => _devices = devices);
    } on UnlockServiceException catch (error) {
      debugPrint('devices: the list did not load ($error)');
      if (mounted) setState(() => _couldNotLoad = true);
    }
  }

  void _addingDone() {
    setState(() => _isAdding = false);
    unawaited(_load());
  }

  void _askToRemove(PairedDevice? device) => setState(() {
    _removing = device;
    _couldNotRemove = false;
  });

  Future<void> _remove(PairedDevice device) async {
    setState(() => _removing = null);
    try {
      await widget.api.remove(device.fingerprint);
    } on UnlockServiceException catch (error) {
      debugPrint('devices: removing failed ($error)');
      if (mounted) setState(() => _couldNotRemove = true);
      return;
    }
    if (mounted) await _load();
  }

  @override
  Widget build(BuildContext context) {
    final removing = _removing;
    return Stack(
      children: [
        Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            AioHeader(HeaderProps(place: HeaderPlace.DESKTOP, title: 'Devices')),
            Expanded(
              child: SingleChildScrollView(
                padding: const EdgeInsets.fromLTRB(AioSpace.s24, 0, AioSpace.s24, AioSpace.s24),
                child: Align(
                  alignment: Alignment.topLeft,
                  child: ConstrainedBox(
                    constraints: const BoxConstraints(maxWidth: _columnWidth),
                    child: _isAdding
                        ? AddDevicePanel(api: widget.api, address: widget.address, onDone: _addingDone)
                        : _list(),
                  ),
                ),
              ),
            ),
          ],
        ),
        if (removing != null) _removeDialog(removing),
      ],
    );
  }

  Widget _list() {
    final devices = _devices;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AioSpace.s12,
      children: [
        if (_couldNotRemove)
          AioNotice(
            NoticeProps(
              tone: NoticeTone.ERROR,
              title: 'Could not remove the device',
              text: 'The unlock service did not answer. Try again.',
            ),
          ),
        if (_couldNotLoad) ...[
          AioNotice(
            NoticeProps(
              tone: NoticeTone.ERROR,
              title: 'Could not load the devices',
              text: 'The unlock service did not answer.',
            ),
          ),
          Align(
            alignment: Alignment.centerLeft,
            child: AioTextAction(
              TextActionProps(label: 'Try again', tone: TextActionTone.ACCENT),
              onPress: _load,
            ),
          ),
        ] else if (devices == null)
          AioProgress(ProgressProps(label: 'Loading the devices'))
        else
          Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              AioSectionHeading(SectionHeadingProps(text: 'Paired devices')),
              _DeviceList(
                children: [
                  for (final device in devices)
                    AioOptionRow(
                      OptionRowProps(
                        action: OptionRowAction.REMOVE,
                        actionLabel: 'Remove',
                        app: _deviceGlyph,
                        title: device.name,
                        subtitle: _subtitle(device),
                      ),
                      onPress: () => _askToRemove(device),
                    ),
                ],
              ),
            ],
          ),
        Align(
          alignment: Alignment.centerLeft,
          child: AioButton(
            ButtonProps(kind: ButtonKind.PRIMARY, label: 'Add device', icon: 'add'),
            onPress: () => setState(() => _isAdding = true),
          ),
        ),
      ],
    );
  }

  String _subtitle(PairedDevice device) => [
    shortFingerprint(device.fingerprint),
    if (device.fingerprint == widget.ownFingerprint) 'this device',
    if (device.state == DeviceState.waiting) 'waiting for a confirm' else 'added ${localDateTime(device.added)}',
  ].join(' · ');

  Widget _removeDialog(PairedDevice device) {
    final colours = AioTheme.of(context);
    final isThisDevice = device.fingerprint == widget.ownFingerprint;
    return Positioned.fill(
      child: ColoredBox(
        color: colours.background.withValues(alpha: _scrimOpacity),
        child: Center(
          child: SizedBox(
            width: _dialogWidth,
            child: AioDialog(
              DialogProps(
                form: DialogForm.CENTRED,
                title: 'Remove ${device.name}?',
                text: isThisDevice
                    ? 'This device can no longer reach AIO until it is paired again with a new code.'
                    : 'It can no longer reach AIO. To use it again, pair it with a new code.',
              ),
              children: [
                AioButton(
                  ButtonProps(kind: ButtonKind.QUIET, label: 'Cancel'),
                  onPress: () => _askToRemove(null),
                ),
                AioButton(
                  ButtonProps(kind: ButtonKind.DESTRUCTIVE, label: 'Remove'),
                  onPress: () => _remove(device),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// The rows on the glass surface that cards and tables use.
class _DeviceList extends StatelessWidget {
  const _DeviceList({required this.children});

  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Container(
      padding: const EdgeInsets.symmetric(vertical: AioSpace.s4),
      decoration: BoxDecoration(
        color: colours.surface,
        borderRadius: BorderRadius.circular(AioRadius.s10),
        border: Border.all(color: colours.line),
      ),
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: children),
    );
  }
}
