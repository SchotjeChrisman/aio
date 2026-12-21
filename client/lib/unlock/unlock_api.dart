/// The unlock service's HTTP API (SPEC 2 and 3) as the client sees it: what it answers,
/// read and checked here because it comes over the network.
library;

/// Port 7443: mutual TLS, paired devices only.
const unlockPort = 7443;

/// Port 7444: open only while a pairing code is valid; any client certificate.
const pairingPort = 7444;

enum UnlockPhase { locked, unlocking, unlocked }

/// A wrong passphrase tried while AIO was locked.
class FailedAttempt {
  const FailedAttempt({required this.device, required this.at});

  /// The name of the device it came from.
  final String device;
  final DateTime at;
}

/// `GET /v1/state`.
class UnlockState {
  const UnlockState({required this.state, this.failedAttempts = const [], this.warning});

  final UnlockPhase state;
  final List<FailedAttempt> failedAttempts;

  /// Set when the server's disk is nearly full.
  final String? warning;
}

/// What `POST /v1/unlock` came to.
sealed class UnlockOutcome {
  const UnlockOutcome();
}

class Unlocked extends UnlockOutcome {
  const Unlocked({this.warning});

  /// "runner not ready" when AIO did not report ready within the service's wait.
  final String? warning;
}

class WrongPassphrase extends UnlockOutcome {
  const WrongPassphrase({required this.nextTryIn});

  final Duration nextTryIn;
}

/// A try during the wait after a wrong passphrase.
class MustWait extends UnlockOutcome {
  const MustWait({required this.nextTryIn});

  final Duration nextTryIn;
}

/// Another device is unlocking, or already has.
class AlreadyUnlocking extends UnlockOutcome {
  const AlreadyUnlocking();
}

/// The service failed to open the volume or start AIO; it is locked again.
class UnlockFailed extends UnlockOutcome {
  const UnlockFailed({required this.reason});

  final String reason;
}

enum DeviceState { active, waiting }

class PairedDevice {
  const PairedDevice({required this.name, required this.fingerprint, required this.state, required this.added});

  final String name;
  final String fingerprint;
  final DeviceState state;
  final DateTime added;
}

/// A code a paired device asked for, for a new device to pair with.
class PairCode {
  const PairCode({required this.code, required this.expiresAt});

  final String code;
  final DateTime expiresAt;
}

/// `GET /v1/pair-code/<code>`: still open, used by a new device, or no longer usable.
sealed class PairCodeStatus {
  const PairCodeStatus();
}

class PairCodeOpen extends PairCodeStatus {
  const PairCodeOpen();
}

class PairCodePaired extends PairCodeStatus {
  const PairCodePaired({required this.name, required this.fingerprint});

  final String name;
  final String fingerprint;
}

/// Timed out, killed by wrong tries, replaced by a newer code, or already confirmed.
class PairCodeExpired extends PairCodeStatus {
  const PairCodeExpired();
}

/// The unlock service on 7443, for a paired device. Network failures surface as
/// [UnlockServiceException]s.
abstract interface class UnlockApi {
  Future<UnlockState> state();

  Future<UnlockOutcome> unlock(String passphrase);

  Future<List<PairedDevice>> devices();

  Future<PairCode> newPairCode();

  /// Answers at once unless the code is open, else when it changes or after a while.
  Future<PairCodeStatus> pairCodeStatus(String code);

  Future<void> confirm(String fingerprint);

  Future<void> remove(String fingerprint);
}

/// Port 7444, for a device that is not paired yet.
abstract interface class PairingApi {
  /// The SHA-256 fingerprint of the certificate the server on [host] shows, for the user to
  /// compare with the console before anything is sent.
  Future<String> serverFingerprint(String host);

  /// Pairs this device under [name] with [code], talking only to the server with
  /// [fingerprint]. The first device is in at once; a later one waits for a paired device's
  /// confirm, which the client finds out by trying the runner.
  Future<void> pair({required String host, required String fingerprint, required String code, required String name});
}

/// Why a call to the unlock service failed, in terms the screens can act on.
sealed class UnlockServiceException implements Exception {
  const UnlockServiceException();
}

/// Nothing answers: off the network, the host down, or (on 7444) no code open.
class ServiceUnreachable extends UnlockServiceException {
  const ServiceUnreachable();
}

/// The service did not take this device's certificate: not paired yet, waiting for a
/// confirm, or removed.
class DeviceNotPaired extends UnlockServiceException {
  const DeviceNotPaired();
}

/// The server showed a certificate other than the pinned one.
class WrongServer extends UnlockServiceException {
  const WrongServer();
}

/// An answer whose body is not what the API defines.
class MalformedAnswer extends UnlockServiceException {
  const MalformedAnswer(this.problem);

  final String problem;

  @override
  String toString() => 'MalformedAnswer($problem)';
}

/// An HTTP answer the call did not expect, with the service's `error` text when it sent one.
class ServiceRefused extends UnlockServiceException {
  const ServiceRefused(this.status, this.reason);

  final int status;
  final String? reason;

  @override
  String toString() => 'ServiceRefused($status${reason == null ? '' : ': $reason'})';
}
