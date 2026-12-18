import 'dart:io';
import 'dart:math';

import 'package:aio_client/link/device_identity.dart';
import 'package:aio_client/link/self_signed_certificate.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:flutter_test/flutter_test.dart';

/// Runs openssl (on the host, not a package) and returns its output; fails the test if it fails.
Future<String> openssl(List<String> arguments) async {
  final result = await Process.run('openssl', arguments);
  expect(result.exitCode, 0, reason: 'openssl ${arguments.join(' ')}: ${result.stderr}');
  return '${result.stdout}${result.stderr}';
}

void main() {
  late Directory folder;
  late DeviceIdentity identity;
  late String certificateDer;
  late String certificatePem;
  late String keyPem;
  final made = DateTime.utc(2026, 12, 18, 10);

  setUpAll(() async {
    identity = await createDeviceIdentity(now: made, random: Random(7));
    folder = await Directory.systemTemp.createTemp('aio-certificate-test');
    certificateDer = '${folder.path}/device.der';
    certificatePem = '${folder.path}/device.pem';
    keyPem = '${folder.path}/device.key';
    await File(certificateDer).writeAsBytes(pemDecode(identity.certificatePem));
    await File(certificatePem).writeAsString(identity.certificatePem);
    await File(keyPem).writeAsString(identity.privateKeyPem);
  });

  tearDownAll(() => folder.delete(recursive: true));

  test('openssl reads the DER as an Ed25519 v3 certificate valid 20 years', () async {
    final text = await openssl(['x509', '-inform', 'DER', '-in', certificateDer, '-noout', '-text']);
    expect(text, contains('Version: 3 (0x2)'));
    expect(text, contains('Signature Algorithm: ED25519'));
    expect(text, contains('Public Key Algorithm: ED25519'));
    expect(text, contains('Not Before: Dec 17 10:00:00 2026 GMT'));
    expect(text, contains('Not After : Dec 17 10:00:00 2046 GMT'));
    expect(text, contains('CA:FALSE'));
    expect(text, contains('TLS Web Client Authentication'));
  });

  test("the certificate's signature verifies with its own key", () async {
    final output = await openssl([
      'verify', '-no-CAfile', '-no-CApath', '-partial_chain', '-check_ss_sig', //
      '-trusted', certificatePem, certificatePem,
    ]);
    expect(output, contains('OK'));
  });

  test('the same check fails once a bit of the signature is flipped', () async {
    final der = pemDecode(identity.certificatePem);
    der[der.length - 1] ^= 0x01;
    final tampered = '${folder.path}/tampered.pem';
    await File(tampered).writeAsString(pemEncode('CERTIFICATE', der));
    final result = await Process.run('openssl', [
      'verify', '-no-CAfile', '-no-CApath', '-partial_chain', '-check_ss_sig', //
      '-trusted', tampered, tampered,
    ]);
    expect(result.exitCode, isNot(0));
  });

  test('the private key is the one the certificate holds', () async {
    final fromKey = await openssl(['pkey', '-in', keyPem, '-pubout']);
    final fromCertificate = await openssl(['x509', '-in', certificatePem, '-noout', '-pubkey']);
    expect(fromKey, fromCertificate);
  });

  test('the fingerprint is the SHA-256 of the DER in lower-case hex', () async {
    final output = await openssl(['x509', '-inform', 'DER', '-in', certificateDer, '-noout', '-fingerprint', '-sha256']);
    final fromOpenssl = output.trim().split('=').last.replaceAll(':', '').toLowerCase();
    expect(identity.fingerprint, fromOpenssl);
    expect(identity.fingerprint, matches(RegExp(r'^[0-9a-f]{64}$')));
  });

  test('is made once and then read back from the secure store', () async {
    FlutterSecureStorage.setMockInitialValues({});
    const storage = FlutterSecureStorage();
    final first = await loadOrCreateDeviceIdentity(storage, now: made);
    final again = await loadOrCreateDeviceIdentity(storage, now: made.add(const Duration(days: 1)));
    expect(again.fingerprint, first.fingerprint);
    expect(again.privateKeyPem, first.privateKeyPem);
  });
}
