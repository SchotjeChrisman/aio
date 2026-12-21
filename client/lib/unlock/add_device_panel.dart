import 'dart:async';

import 'package:flutter/widgets.dart';
import 'package:qr_flutter/qr_flutter.dart';

import '../components/actions/button.dart';
import '../components/content/card.dart';
import '../components/content/details.dart';
import '../components/feedback/notice.dart';
import '../components/feedback/progress.dart';
import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../link/runner_connection.dart';
import '../protocol/catalog.g.dart';
import 'fingerprint_text.dart';
import 'local_time.dart';
import 'pairing_text.dart';
import 'unlock_api.dart';

const _qrSide = 200.0;
const _qrQuietZone = AioSpace.s16;

/// The service holds each `open` answer up to 25 s; this gap keeps a service that answers
/// at once from being asked in a tight loop.
const _pollGap = Duration(seconds: 1);

/// Where adding a device has got to.
sealed class _Stage {
  const _Stage();
}

class _AskingForCode extends _Stage {
  const _AskingForCode();
}

class _ShowingCode extends _Stage {
  const _ShowingCode(this.code);

  final PairCode code;
}

class _ConfirmingDevice extends _Stage {
  const _ConfirmingDevice(this.device);

  final PairCodePaired device;
}

class _Working extends _Stage {
  const _Working();
}

class _CodeExpired extends _Stage {
  const _CodeExpired();
}

class _Failed extends _Stage {
  const _Failed();
}

/// SPEC 3's Add device on a paired device: asks for a code, shows it as a QR code and as
/// text, waits for the new device to pair, then asks "Add `name`?" with the first characters
/// of its fingerprint.
class AddDevicePanel extends StatefulWidget {
  const AddDevicePanel({super.key, required this.api, required this.address, required this.onDone});

  final UnlockApi api;

  /// The runner's address and pinned fingerprint, which the new device needs.
  final RunnerAddress address;

  /// Adding ended: confirmed, declined or given up.
  final VoidCallback onDone;

  @override
  State<AddDevicePanel> createState() => _AddDevicePanelState();
}

class _AddDevicePanelState extends State<AddDevicePanel> {
  _Stage _stage = const _AskingForCode();

  /// Counts codes asked for, so a wait for an earlier one stops when it answers.
  var _run = 0;

  @override
  void initState() {
    super.initState();
    unawaited(_start());
  }

  @override
  void dispose() {
    _run++;
    super.dispose();
  }

  bool _isCurrent(int run) => mounted && run == _run;

  Future<void> _start() async {
    final run = ++_run;
    setState(() => _stage = const _AskingForCode());
    final PairCode code;
    try {
      code = await widget.api.newPairCode();
    } on UnlockServiceException catch (error) {
      _fail(run, error);
      return;
    }
    if (!_isCurrent(run)) return;
    setState(() => _stage = _ShowingCode(code));
    await _waitForDevice(code, run);
  }

  Future<void> _waitForDevice(PairCode code, int run) async {
    while (true) {
      final PairCodeStatus status;
      try {
        status = await widget.api.pairCodeStatus(code.code);
      } on UnlockServiceException catch (error) {
        _fail(run, error);
        return;
      }
      if (!_isCurrent(run)) return;
      switch (status) {
        case PairCodeOpen():
          await Future<void>.delayed(_pollGap);
          if (!_isCurrent(run)) return;
        case PairCodePaired paired:
          setState(() => _stage = _ConfirmingDevice(paired));
          return;
        case PairCodeExpired():
          setState(() => _stage = const _CodeExpired());
          return;
      }
    }
  }

  /// Confirms the new device, or with [isAdded] false drops its waiting fingerprint at once
  /// instead of when the code runs out.
  Future<void> _answer(PairCodePaired device, {required bool isAdded}) async {
    final run = _run;
    setState(() => _stage = const _Working());
    try {
      if (isAdded) {
        await widget.api.confirm(device.fingerprint);
      } else {
        await widget.api.remove(device.fingerprint);
      }
    } on UnlockServiceException catch (error) {
      _fail(run, error);
      return;
    }
    if (_isCurrent(run)) widget.onDone();
  }

  void _fail(int run, UnlockServiceException error) {
    debugPrint('add device: the unlock service failed ($error)');
    if (_isCurrent(run)) setState(() => _stage = const _Failed());
  }

  @override
  Widget build(BuildContext context) => switch (_stage) {
    _AskingForCode() => AioProgress(ProgressProps(label: 'Making a pairing code')),
    _Working() => AioProgress(ProgressProps(label: 'Telling AIO')),
    _ShowingCode(:final code) => _codeCard(code),
    _ConfirmingDevice(:final device) => _confirmCard(device),
    _CodeExpired() => _endNotice(
      NoticeProps(
        tone: NoticeTone.WARNING,
        title: 'The pairing code ran out',
        text: 'No new device used it in time, or a newer code replaced it.',
      ),
    ),
    _Failed() => _endNotice(
      NoticeProps(tone: NoticeTone.ERROR, title: 'Could not add a device', text: 'The unlock service did not answer.'),
    ),
  };

  Widget _codeCard(PairCode code) {
    final colours = AioTheme.of(context);
    final address = widget.address;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AioSpace.s16,
      children: [
        AioCard(
          CardProps(title: 'Add a device', note: 'Works until ${localClockTime(code.expiresAt)}'),
          children: [
            Text(
              'On the new device, type the server and the code at its first start, or scan the QR code.',
              style: AioType.s14RegularParagraph.copyWith(color: colours.text),
            ),
            Padding(
              padding: const EdgeInsets.symmetric(vertical: AioSpace.s8),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                spacing: AioSpace.s16,
                children: [
                  _PairingQrCode(
                    payload: pairingPayload(server: address.server, code: code.code, fingerprint: address.fingerprint),
                  ),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      spacing: AioSpace.s12,
                      children: [
                        AioDetails(
                          DetailsProps(
                            rows: [
                              LabelledValue(label: 'Server', value: address.server),
                              LabelledValue(label: 'Code', value: code.code),
                            ],
                          ),
                        ),
                        FingerprintText(label: 'Server fingerprint', fingerprint: address.fingerprint),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
        AioProgress(ProgressProps(label: 'Waiting for the new device')),
        Align(
          alignment: Alignment.centerLeft,
          child: AioButton(
            ButtonProps(kind: ButtonKind.QUIET, label: 'Cancel'),
            onPress: widget.onDone,
          ),
        ),
      ],
    );
  }

  Widget _confirmCard(PairCodePaired device) {
    final colours = AioTheme.of(context);
    return AioCard(
      CardProps(title: 'Add ${device.name}?'),
      children: [
        Text(
          'Add it only if the new device shows the same code.',
          style: AioType.s14RegularParagraph.copyWith(color: colours.text),
        ),
        AioDetails(
          DetailsProps(
            rows: [
              LabelledValue(label: 'Device', value: device.name),
              LabelledValue(label: 'Code', value: shortFingerprint(device.fingerprint)),
            ],
          ),
        ),
        Padding(
          padding: const EdgeInsets.only(top: AioSpace.s8, bottom: AioSpace.s6),
          child: Row(
            spacing: AioSpace.s8,
            children: [
              AioButton(
                ButtonProps(kind: ButtonKind.PRIMARY, label: 'Add'),
                onPress: () => _answer(device, isAdded: true),
              ),
              AioButton(
                ButtonProps(kind: ButtonKind.SECONDARY, label: "Don't add"),
                onPress: () => _answer(device, isAdded: false),
              ),
            ],
          ),
        ),
      ],
    );
  }

  Widget _endNotice(NoticeProps notice) => Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    spacing: AioSpace.s16,
    children: [
      AioNotice(notice),
      Row(
        spacing: AioSpace.s8,
        children: [
          AioButton(
            ButtonProps(kind: ButtonKind.PRIMARY, label: 'New code'),
            onPress: _start,
          ),
          AioButton(
            ButtonProps(kind: ButtonKind.QUIET, label: 'Cancel'),
            onPress: widget.onDone,
          ),
        ],
      ),
    ],
  );
}

/// The pairing payload as a QR code, dark on the light field in both themes, because many
/// scanners read no inverted codes.
class _PairingQrCode extends StatelessWidget {
  const _PairingQrCode({required this.payload});

  final String payload;

  @override
  Widget build(BuildContext context) {
    const ink = AioColours.light;
    return Semantics(
      label: 'QR code with the server, the code and the server fingerprint',
      child: Container(
        width: _qrSide,
        height: _qrSide,
        padding: const EdgeInsets.all(_qrQuietZone),
        decoration: BoxDecoration(color: ink.field, borderRadius: BorderRadius.circular(AioRadius.s10)),
        child: CustomPaint(
          painter: QrPainter(
            data: payload,
            version: QrVersions.auto,
            eyeStyle: QrEyeStyle(eyeShape: QrEyeShape.square, color: ink.text),
            dataModuleStyle: QrDataModuleStyle(dataModuleShape: QrDataModuleShape.square, color: ink.text),
          ),
        ),
      ),
    );
  }
}
