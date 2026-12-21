import 'dart:async';

import 'package:flutter/widgets.dart';

import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../link/runner_connection.dart';
import '../link/runner_link.dart';
import '../session/client_session.dart';
import '../unlock/devices_screen.dart';
import '../unlock/lock_watch.dart';
import '../unlock/locked_screen.dart';
import '../unlock/not_paired_screen.dart';
import '../unlock/pairing_screen.dart';
import '../unlock/unlock_api.dart';
import 'desktop_shell.dart';
import 'link_screens.dart';

/// What the pairing and devices screens show about this device.
class DeviceFacts {
  const DeviceFacts({required this.fingerprint, required this.name});

  final String fingerprint;
  final String name;
}

/// The AIO client: the light theme, or the dark one when the system is dark, around the
/// screen the link's state calls for.
class ClientApp extends StatelessWidget {
  const ClientApp({
    super.key,
    required this.session,
    required this.device,
    required this.address,
    required this.onSaveAddress,
    required this.unlockApiFor,
    required this.pairing,
  });

  final ClientSession session;
  final DeviceFacts device;

  /// The runner's address from the secure store; null until this device has paired.
  final RunnerAddress? address;

  /// Keeps a paired address and connects the link to it.
  final Future<void> Function(RunnerAddress address) onSaveAddress;

  /// The unlock service beside the runner at an address.
  final UnlockApi Function(RunnerAddress address) unlockApiFor;
  final PairingApi pairing;

  @override
  Widget build(BuildContext context) {
    return WidgetsApp(
      title: 'AIO',
      color: AioColours.light.accent,
      debugShowCheckedModeBanner: false,
      builder: (context, _) {
        final isDark = MediaQuery.platformBrightnessOf(context) == Brightness.dark;
        return AioTheme(
          colours: isDark ? AioColours.dark : AioColours.light,
          child: AioPage(
            child: _LinkGate(
              session: session,
              device: device,
              address: address,
              onSaveAddress: onSaveAddress,
              unlockApiFor: unlockApiFor,
              pairing: pairing,
            ),
          ),
        );
      },
    );
  }
}

/// Picks the screen for the link's state and, while the runner cannot be reached, for what
/// the unlock service says. Once the runner has answered in this run, the shell stays through
/// drops, so screens already shown are never replaced by a blank one; only locked and not
/// paired replace it, since nothing new can come until the user acts.
class _LinkGate extends StatefulWidget {
  const _LinkGate({
    required this.session,
    required this.device,
    required this.address,
    required this.onSaveAddress,
    required this.unlockApiFor,
    required this.pairing,
  });

  final ClientSession session;
  final DeviceFacts device;
  final RunnerAddress? address;
  final Future<void> Function(RunnerAddress address) onSaveAddress;
  final UnlockApi Function(RunnerAddress address) unlockApiFor;
  final PairingApi pairing;

  @override
  State<_LinkGate> createState() => _LinkGateState();
}

class _LinkGateState extends State<_LinkGate> {
  var _hasConnected = false;
  late var _address = widget.address;
  var _isPairing = false;
  late final _watch = LockWatch(link: _link, api: () => _unlockApi);

  RunnerLink get _link => widget.session.link;

  UnlockApi? get _unlockApi {
    final address = _address;
    return address == null ? null : widget.unlockApiFor(address);
  }

  @override
  void dispose() {
    _watch.dispose();
    super.dispose();
  }

  Future<void> _paired(RunnerAddress address) async {
    await widget.onSaveAddress(address);
    if (!mounted) return;
    setState(() {
      _address = address;
      _isPairing = false;
    });
    _watch.reset();
  }

  void _showPairing(bool isShown) => setState(() => _isPairing = isShown);

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge([_link.phase, _watch]),
      builder: (context, _) {
        final phase = _link.phase.value;
        if (phase == LinkPhase.connected) _hasConnected = true;
        if (phase == LinkPhase.refused) return const UpdateScreen();
        final address = _address;
        if (address == null || _isPairing) {
          return PairingScreen(
            pairing: widget.pairing,
            deviceName: widget.device.name,
            onPaired: _paired,
            onCancel: address == null ? null : () => _showPairing(false),
          );
        }
        if (phase != LinkPhase.connected) {
          final waiting = _waitingScreen(address, phase);
          if (waiting != null) return waiting;
        }
        return DesktopShell(
          session: widget.session,
          phase: phase,
          onRetry: _link.retryNow,
          devicesPlace: (context) => DevicesScreen(
            api: widget.unlockApiFor(address),
            address: address,
            ownFingerprint: widget.device.fingerprint,
          ),
        );
      },
    );
  }

  /// The screen for a runner that does not answer, or null to keep the shell drawn.
  Widget? _waitingScreen(RunnerAddress address, LinkPhase phase) {
    switch (_watch.condition) {
      case ServerCondition.locked || ServerCondition.unlocking:
        return LockedScreen(
          api: widget.unlockApiFor(address),
          state: _watch.state,
          onUnlocked: (warning) => _watch.markUnlocked(warning: warning),
          onCheckAgain: _watch.checkNow,
        );
      case ServerCondition.notPaired:
        return NotPairedScreen(
          deviceName: widget.device.name,
          deviceFingerprint: widget.device.fingerprint,
          server: address.server,
          onPairAgain: () => _showPairing(true),
        );
      case ServerCondition.serviceUnreachable || ServerCondition.unlocked || ServerCondition.unknown:
        if (_hasConnected) return null;
        if (phase == LinkPhase.unreachable && _watch.condition == ServerCondition.serviceUnreachable) {
          return UnreachableScreen(onRetry: _retry, onChangeServer: () => _showPairing(true));
        }
        return ConnectingScreen(unlockWarning: _watch.unlockWarning);
    }
  }

  void _retry() {
    _link.retryNow();
    unawaited(_watch.checkNow());
  }
}
