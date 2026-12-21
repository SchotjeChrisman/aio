import 'package:aio_client/unlock/pairing_text.dart';
import 'package:flutter_test/flutter_test.dart';

const _fingerprint = '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef';

void main() {
  group('parsePairingCode', () {
    test('takes 10 base32 characters, upper-casing them and dropping spaces and dashes', () {
      expect(parsePairingCode('ABCDE23456'), 'ABCDE23456');
      expect(parsePairingCode(' abcde-23456\n'), 'ABCDE23456');
      expect(parsePairingCode('ABCDE 234 56'), 'ABCDE23456');
    });

    test('refuses a wrong length or a character outside base32', () {
      for (final typed in ['', 'ABCDE2345', 'ABCDE234567', 'ABCDE23451', 'ABCDE23458', 'ABCDE2345!']) {
        expect(parsePairingCode(typed), isNull, reason: typed);
      }
    });
  });

  test('shows the first 8 characters of a fingerprint, and all of it in groups of four', () {
    expect(shortFingerprint(_fingerprint), '01234567');
    expect(
      groupedFingerprint(_fingerprint),
      '0123 4567 89ab cdef 0123 4567 89ab cdef 0123 4567 89ab cdef 0123 4567 89ab cdef',
    );
  });

  test('the QR payload is an aio://pair URI that gives back the server, code and fingerprint', () {
    final payload = pairingPayload(server: '[fd00::7]:8443', code: 'ABCDE23456', fingerprint: _fingerprint);
    final uri = Uri.parse(payload);
    expect((uri.scheme, uri.host), ('aio', 'pair'));
    expect(uri.queryParameters, {'server': '[fd00::7]:8443', 'code': 'ABCDE23456', 'fingerprint': _fingerprint});
  });
}
