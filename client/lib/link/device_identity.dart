import 'dart:math';

import 'package:cryptography/cryptography.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import 'self_signed_certificate.dart';

const _keyEntry = 'device_key_pem';
const _certificateEntry = 'device_certificate_pem';
const _validYears = 20;
const _commonName = 'AIO device';

/// Back-dates the certificate so a runner whose clock is a little ahead does not find it
/// not yet valid.
const _clockSlack = Duration(days: 1);

/// This device's TLS key and self-signed certificate, both PEM, as SecurityContext takes them.
class DeviceIdentity {
  const DeviceIdentity({required this.privateKeyPem, required this.certificatePem});

  final String privateKeyPem;
  final String certificatePem;

  String get fingerprint => certificateFingerprint(pemDecode(certificatePem));
}

/// The identity kept in the secure store, made and kept there on first start.
Future<DeviceIdentity> loadOrCreateDeviceIdentity(FlutterSecureStorage storage, {required DateTime now}) async {
  final privateKeyPem = await storage.read(key: _keyEntry);
  final certificatePem = await storage.read(key: _certificateEntry);
  if (privateKeyPem != null && certificatePem != null) {
    return DeviceIdentity(privateKeyPem: privateKeyPem, certificatePem: certificatePem);
  }
  final identity = await createDeviceIdentity(now: now, random: Random.secure());
  await storage.write(key: _keyEntry, value: identity.privateKeyPem);
  await storage.write(key: _certificateEntry, value: identity.certificatePem);
  return identity;
}

/// A new Ed25519 key and its certificate, valid [_validYears] years from [now].
Future<DeviceIdentity> createDeviceIdentity({required DateTime now, required Random random}) async {
  final algorithm = Ed25519();
  final keyPair = await algorithm.newKeyPair();
  final publicKey = await keyPair.extractPublicKey();
  final notBefore = now.toUtc().subtract(_clockSlack);
  final fields = CertificateFields(
    commonName: _commonName,
    serialNumber: _serialNumber(random),
    notBefore: notBefore,
    notAfter: DateTime.utc(notBefore.year + _validYears, notBefore.month, notBefore.day, notBefore.hour),
  );
  final der = await selfSignedCertificateDer(
    fields: fields,
    publicKey: publicKey.bytes,
    sign: (message) async => (await algorithm.sign(message, keyPair: keyPair)).bytes,
  );
  return DeviceIdentity(
    privateKeyPem: pemEncode('PRIVATE KEY', ed25519PrivateKeyDer(await keyPair.extractPrivateKeyBytes())),
    certificatePem: pemEncode('CERTIFICATE', der),
  );
}

/// 16 random bytes with the top bit clear, so the serial stays positive and within 20 octets.
List<int> _serialNumber(Random random) {
  final bytes = List<int>.generate(16, (_) => random.nextInt(256));
  bytes[0] = (bytes[0] & 0x7f) | 0x01;
  return bytes;
}
