import 'dart:async';

import 'package:flutter/foundation.dart';

import '../link/runner_link.dart';
import 'unlock_api.dart';

/// SPEC 2: a client showing the locked screen asks again every 30 s; nothing can push while
/// AIO is locked.
const statePollInterval = Duration(seconds: 30);

/// What the unlock service said the last time the runner could not be reached.
enum ServerCondition {
  /// Not asked since the runner was last reachable.
  unknown,

  /// The unlock service does not answer either.
  serviceUnreachable,

  /// The service refused this device's certificate: waiting for a confirm, or removed.
  notPaired,
  locked,
  unlocking,

  /// Unlocked, so the runner should answer soon.
  unlocked,
}

/// Asks the unlock service why, whenever the runner cannot be reached, and again every
/// [pollInterval] while that lasts. On unlocked it has the link try the runner at once.
class LockWatch extends ChangeNotifier {
  LockWatch({required this.link, required this.api, this.pollInterval = statePollInterval}) {
    link.phase.addListener(_phaseChanged);
    _phaseChanged();
  }

  final RunnerLink link;

  /// The service at the address in use; null while this device has none.
  final UnlockApi? Function() api;
  final Duration pollInterval;

  var condition = ServerCondition.unknown;

  /// The last state the service gave, with its failed attempts and warning.
  UnlockState? state;

  /// A warning from the unlock that this device made ("runner not ready").
  String? unlockWarning;

  Timer? _pollTimer;

  /// Counts checks, so an answer that a newer check or a reset overtook is dropped.
  var _latestCheck = 0;
  var _isDisposed = false;

  /// Asks the service now.
  Future<void> checkNow() async {
    final service = api();
    if (service == null) return;
    final check = ++_latestCheck;
    UnlockState? answered;
    ServerCondition next;
    try {
      answered = await service.state();
      next = switch (answered.state) {
        UnlockPhase.locked => ServerCondition.locked,
        UnlockPhase.unlocking => ServerCondition.unlocking,
        UnlockPhase.unlocked => ServerCondition.unlocked,
      };
    } on DeviceNotPaired {
      next = ServerCondition.notPaired;
    } on UnlockServiceException catch (error) {
      debugPrint('lock watch: the unlock service did not answer ($error)');
      next = ServerCondition.serviceUnreachable;
    }
    if (_isDisposed || check != _latestCheck) return;
    condition = next;
    state = answered;
    notifyListeners();
    if (next == ServerCondition.unlocked) link.retryNow();
  }

  /// This device unlocked AIO: the runner is tried at once.
  void markUnlocked({String? warning}) {
    _latestCheck++;
    condition = ServerCondition.unlocked;
    unlockWarning = warning;
    notifyListeners();
    link.retryNow();
  }

  /// Forgets what the service said, after the address changed.
  void reset() {
    _latestCheck++;
    _stopPolling();
    _forget();
    notifyListeners();
    _phaseChanged();
  }

  void _phaseChanged() {
    switch (link.phase.value) {
      case LinkPhase.connected:
        _latestCheck++;
        _stopPolling();
        _forget();
        notifyListeners();
      case LinkPhase.unreachable:
        if (_pollTimer != null) return;
        _pollTimer = Timer.periodic(pollInterval, (_) => unawaited(checkNow()));
        unawaited(checkNow());
      case LinkPhase.connecting || LinkPhase.refused:
        break;
    }
  }

  void _forget() {
    condition = ServerCondition.unknown;
    state = null;
    unlockWarning = null;
  }

  void _stopPolling() {
    _pollTimer?.cancel();
    _pollTimer = null;
  }

  @override
  void dispose() {
    _isDisposed = true;
    _stopPolling();
    link.phase.removeListener(_phaseChanged);
    super.dispose();
  }
}
