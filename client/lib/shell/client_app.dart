import 'package:flutter/widgets.dart';

import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../link/runner_connection.dart';
import '../link/runner_link.dart';
import '../session/client_session.dart';
import 'desktop_shell.dart';
import 'link_screens.dart';

/// What the setup screen shows about this device.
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
    required this.isFirstRun,
    required this.address,
    required this.onSaveAddress,
  });

  final ClientSession session;
  final DeviceFacts device;

  /// No runner has let this device in yet.
  final bool isFirstRun;

  /// The runner's address from the secure store; null until the user types one.
  final RunnerAddress? address;

  /// Keeps a typed address and connects the link to it.
  final Future<void> Function(RunnerAddress address) onSaveAddress;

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
              isFirstRun: isFirstRun,
              address: address,
              onSaveAddress: onSaveAddress,
            ),
          ),
        );
      },
    );
  }
}

/// Picks the screen for the link's state. Once the runner has answered in this run, the
/// shell stays, so screens already shown are never replaced by a blank one.
class _LinkGate extends StatefulWidget {
  const _LinkGate({
    required this.session,
    required this.device,
    required this.isFirstRun,
    required this.address,
    required this.onSaveAddress,
  });

  final ClientSession session;
  final DeviceFacts device;
  final bool isFirstRun;
  final RunnerAddress? address;
  final Future<void> Function(RunnerAddress address) onSaveAddress;

  @override
  State<_LinkGate> createState() => _LinkGateState();
}

class _LinkGateState extends State<_LinkGate> {
  var _hasConnected = false;
  late var _address = widget.address;

  /// A runner let this device in, at the current address.
  late var _isLetIn = !widget.isFirstRun;
  var _isChangingServer = false;

  RunnerLink get _link => widget.session.link;

  /// A new address may be another runner, which has to let this device in first.
  Future<void> _saveAddress(RunnerAddress address) async {
    await widget.onSaveAddress(address);
    if (!mounted) return;
    setState(() {
      _address = address;
      _isLetIn = false;
      _isChangingServer = false;
    });
  }

  void _showServerSettings(bool isShown) => setState(() => _isChangingServer = isShown);

  @override
  Widget build(BuildContext context) {
    return ValueListenableBuilder(
      valueListenable: _link.phase,
      builder: (context, phase, _) {
        if (phase == LinkPhase.connected) _hasConnected = true;
        if (phase == LinkPhase.refused) return const UpdateScreen();
        if (_hasConnected) return DesktopShell(session: widget.session, phase: phase, onRetry: _link.retryNow);
        final address = _address;
        if (address == null || _isChangingServer) {
          return ServerSettingsScreen(
            current: address,
            onSave: _saveAddress,
            onCancel: address == null ? null : () => _showServerSettings(false),
          );
        }
        if (!_isLetIn) {
          return SetupScreen(
            fingerprint: widget.device.fingerprint,
            deviceName: widget.device.name,
            server: address.server,
            onChangeServer: () => _showServerSettings(true),
          );
        }
        if (phase == LinkPhase.unreachable) {
          return UnreachableScreen(onRetry: _link.retryNow, onChangeServer: () => _showServerSettings(true));
        }
        return const ConnectingScreen();
      },
    );
  }
}
