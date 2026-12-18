/// A self-signed X.509 v3 certificate for an Ed25519 key (RFC 5280, RFC 8410), made by
/// this device for mutual TLS: no certificate authority, the runner pins its fingerprint.
library;

import 'dart:convert';

import 'package:cryptography/dart.dart';

import 'der.dart';

const _ed25519 = '1.3.101.112';
const _commonName = '2.5.4.3';
const _basicConstraints = '2.5.29.19';
const _keyUsage = '2.5.29.15';
const _extendedKeyUsage = '2.5.29.37';
const _clientAuthentication = '1.3.6.1.5.5.7.3.2';
const _keyUsageDigitalSignature = [0x80];

/// What the certificate says, apart from its key and signature.
class CertificateFields {
  const CertificateFields({
    required this.commonName,
    required this.serialNumber,
    required this.notBefore,
    required this.notAfter,
  });

  final String commonName;

  /// Big-endian bytes; RFC 5280 asks for at most 20 octets.
  final List<int> serialNumber;
  final DateTime notBefore;
  final DateTime notAfter;
}

/// The certificate's DER. [sign] signs the to-be-signed part with the private key that
/// belongs to [publicKey].
Future<List<int>> selfSignedCertificateDer({
  required CertificateFields fields,
  required List<int> publicKey,
  required Future<List<int>> Function(List<int> message) sign,
}) async {
  final tbs = _toBeSigned(fields, publicKey);
  final signature = await sign(tbs);
  return derSequence([tbs, _ed25519Algorithm(), derBitString(signature)]);
}

List<int> _toBeSigned(CertificateFields fields, List<int> publicKey) {
  final name = derSequence([
    derSet([
      derSequence([derObjectIdentifier(_commonName), derUtf8String(fields.commonName)]),
    ]),
  ]);
  return derSequence([
    derExplicit(0, derSmallInteger(2)), // v3, so the extensions below are allowed
    derUnsignedInteger(fields.serialNumber),
    _ed25519Algorithm(),
    name,
    derSequence([derTime(fields.notBefore), derTime(fields.notAfter)]),
    name,
    derSequence([_ed25519Algorithm(), derBitString(publicKey)]),
    derExplicit(3, derSequence(_clientExtensions())),
  ]);
}

/// Marks the certificate as an end entity that signs for TLS client authentication, which
/// certificate parsers such as webpki expect even when the certificate is only pinned.
List<List<int>> _clientExtensions() => [
  _extension(_basicConstraints, critical: true, value: derSequence([])),
  _extension(_keyUsage, critical: true, value: derBitString(_keyUsageDigitalSignature, unusedBits: 7)),
  _extension(_extendedKeyUsage, critical: false, value: derSequence([derObjectIdentifier(_clientAuthentication)])),
];

List<int> _extension(String identifier, {required bool critical, required List<int> value}) => derSequence([
  derObjectIdentifier(identifier),
  if (critical) derBoolean(true),
  derOctetString(value),
]);

List<int> _ed25519Algorithm() => derSequence([derObjectIdentifier(_ed25519)]);

/// RFC 8410's PKCS #8 form of an Ed25519 private key, from its 32-byte seed.
List<int> ed25519PrivateKeyDer(List<int> seed) => derSequence([
  derSmallInteger(0),
  _ed25519Algorithm(),
  derOctetString(derOctetString(seed)),
]);

/// The certificate's fingerprint as the runner's devices.json records it: SHA-256 of the
/// DER, in lower-case hex.
String certificateFingerprint(List<int> der) =>
    const DartSha256().hashSync(der).bytes.map((byte) => byte.toRadixString(16).padLeft(2, '0')).join();

String pemEncode(String label, List<int> der) {
  final body = base64.encode(der);
  final lines = [for (var start = 0; start < body.length; start += 64) body.substring(start, (start + 64).clamp(0, body.length))];
  return '-----BEGIN $label-----\n${lines.join('\n')}\n-----END $label-----\n';
}

List<int> pemDecode(String pem) {
  final body = pem.split('\n').where((line) => line.isNotEmpty && !line.startsWith('-----')).join();
  return base64.decode(body);
}
