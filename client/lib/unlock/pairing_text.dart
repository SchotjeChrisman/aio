/// What the user types or compares while pairing: the code, the QR payload, and the short
/// form of a device fingerprint.
library;

/// SPEC 3: 10 characters of base32 (RFC 4648's alphabet).
final _codePattern = RegExp(r'^[A-Z2-7]{10}$');
final _codeSeparators = RegExp(r'[\s-]');

/// How much of a device fingerprint the two devices show for the user to compare.
const shortFingerprintLength = 8;

/// [typed] as the service's upper-case code, or null. Spaces, dashes and lower case are
/// accepted because people copy codes that way.
String? parsePairingCode(String typed) {
  final code = typed.replaceAll(_codeSeparators, '').toUpperCase();
  return _codePattern.hasMatch(code) ? code : null;
}

/// The characters per group when a whole fingerprint is shown, so it can be compared a
/// group at a time.
const _fingerprintGroupLength = 4;

String shortFingerprint(String fingerprint) => fingerprint.substring(0, shortFingerprintLength);

/// [fingerprint] in groups of four, split by spaces.
String groupedFingerprint(String fingerprint) => [
  for (var start = 0; start < fingerprint.length; start += _fingerprintGroupLength)
    fingerprint.substring(start, (start + _fingerprintGroupLength).clamp(0, fingerprint.length)),
].join(' ');

/// SPEC 3's QR payload: `aio://pair?server=<host:port>&code=<code>&fingerprint=<hex>`, so a
/// new device that scans it knows the server before it trusts it.
String pairingPayload({required String server, required String code, required String fingerprint}) => Uri(
  scheme: 'aio',
  host: 'pair',
  queryParameters: {'server': server, 'code': code, 'fingerprint': fingerprint},
).toString();
