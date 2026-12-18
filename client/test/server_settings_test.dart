import 'package:aio_client/link/runner_connection.dart';
import 'package:aio_client/link/server_settings.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:flutter_test/flutter_test.dart';

const _fingerprint = '0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef';

void main() {
  group('parseServer', () {
    test('takes host:port with a name, an IPv4 or a bracketed IPv6 host', () {
      expect(parseServer('aio.dev.internal:8443'), 'aio.dev.internal:8443');
      expect(parseServer('  localhost:8443\n'), 'localhost:8443');
      expect(parseServer('192.168.1.5:443'), '192.168.1.5:443');
      expect(parseServer('[::1]:8443'), '[::1]:8443');
      expect(parseServer('aio:08443'), 'aio:8443');
      expect(parseServer('aio:1'), 'aio:1');
      expect(parseServer('aio:65535'), 'aio:65535');
    });

    test('refuses anything else', () {
      for (final typed in [
        '',
        'aio.dev.internal',
        ':8443',
        'aio:',
        'aio:0',
        'aio:65536',
        'aio:0x50',
        'aio:+80',
        'aio:-1',
        'wss://aio:8443',
        'aio:8443/v1/ws',
        '::1:8443',
        'ai o:8443',
        'user@aio:8443',
      ]) {
        expect(parseServer(typed), isNull, reason: typed);
      }
    });
  });

  group('parseFingerprint', () {
    test('keeps 64 hex characters as lower case, dropping spaces and colons', () {
      expect(parseFingerprint(_fingerprint), _fingerprint);
      final openssl = [
        for (var at = 0; at < _fingerprint.length; at += 2) _fingerprint.substring(at, at + 2).toUpperCase(),
      ].join(':');
      expect(parseFingerprint(openssl), _fingerprint);
      expect(parseFingerprint(' ${_fingerprint.substring(0, 32)}\n ${_fingerprint.substring(32)} '), _fingerprint);
    });

    test('refuses a wrong length or a character that is not hex', () {
      expect(parseFingerprint(_fingerprint.substring(1)), isNull);
      expect(parseFingerprint('${_fingerprint}0'), isNull);
      expect(parseFingerprint('g${_fingerprint.substring(1)}'), isNull);
      expect(parseFingerprint(''), isNull);
    });
  });

  group('the secure store', () {
    test('has no address until one is saved, then gives it back', () async {
      FlutterSecureStorage.setMockInitialValues({});
      const storage = FlutterSecureStorage();
      expect(await loadRunnerAddress(storage), isNull);
      await saveRunnerAddress(storage, const RunnerAddress(server: 'aio:8443', fingerprint: _fingerprint));
      final loaded = await loadRunnerAddress(storage);
      expect((loaded?.server, loaded?.fingerprint), ('aio:8443', _fingerprint));
    });

    test('a half-kept address counts as none', () async {
      FlutterSecureStorage.setMockInitialValues({'runner_server': 'aio:8443'});
      expect(await loadRunnerAddress(const FlutterSecureStorage()), isNull);
    });
  });
}
