import 'dart:async';

import 'package:aio_client/unlock/unlock_api.dart';

const theServerFingerprint = '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef';
const phoneFingerprint = 'f00dfeed00112233445566778899aabbccddeeff00112233445566778899aabb';

/// An unlock service the tests script: each call answers from the fields below, and what
/// the client sent is recorded.
class FakeUnlockApi implements UnlockApi {
  /// Thrown by [state] instead of answering, when set.
  UnlockServiceException? stateFailure = const ServiceUnreachable();
  UnlockState currentState = const UnlockState(state: UnlockPhase.locked);
  var stateCalls = 0;

  /// Answers to [unlock], first first.
  final unlockOutcomes = <UnlockOutcome>[];
  final passphrases = <String>[];

  List<PairedDevice> pairedDevices = [];
  PairCode pairCode = PairCode(code: 'ABCDE23456', expiresAt: DateTime.utc(2026, 12, 21, 10, 15));
  var pairCodesMade = 0;

  /// One per [pairCodeStatus] call, for the test to complete.
  final pairCodeAnswers = <Completer<PairCodeStatus>>[];
  final confirmed = <String>[];
  final removed = <String>[];

  /// Thrown by [remove] and [devices] when set.
  UnlockServiceException? deviceFailure;

  @override
  Future<UnlockState> state() async {
    stateCalls++;
    final failure = stateFailure;
    if (failure != null) throw failure;
    return currentState;
  }

  @override
  Future<UnlockOutcome> unlock(String passphrase) async {
    passphrases.add(passphrase);
    return unlockOutcomes.removeAt(0);
  }

  @override
  Future<List<PairedDevice>> devices() async {
    final failure = deviceFailure;
    if (failure != null) throw failure;
    return pairedDevices;
  }

  @override
  Future<PairCode> newPairCode() async {
    pairCodesMade++;
    return pairCode;
  }

  @override
  Future<PairCodeStatus> pairCodeStatus(String code) {
    final answer = Completer<PairCodeStatus>();
    pairCodeAnswers.add(answer);
    return answer.future;
  }

  @override
  Future<void> confirm(String fingerprint) async => confirmed.add(fingerprint);

  @override
  Future<void> remove(String fingerprint) async {
    final failure = deviceFailure;
    if (failure != null) throw failure;
    removed.add(fingerprint);
    pairedDevices = pairedDevices.where((device) => device.fingerprint != fingerprint).toList();
  }
}

/// Port 7444 as the tests script it.
class FakePairingApi implements PairingApi {
  var fingerprint = theServerFingerprint;
  UnlockServiceException? reachFailure;
  UnlockServiceException? pairFailure;
  final reachedHosts = <String>[];
  final pairings = <({String host, String fingerprint, String code, String name})>[];

  @override
  Future<String> serverFingerprint(String host) async {
    reachedHosts.add(host);
    final failure = reachFailure;
    if (failure != null) throw failure;
    return fingerprint;
  }

  @override
  Future<void> pair({
    required String host,
    required String fingerprint,
    required String code,
    required String name,
  }) async {
    pairings.add((host: host, fingerprint: fingerprint, code: code, name: name));
    final failure = pairFailure;
    if (failure != null) throw failure;
  }
}
