import 'dart:convert';
import 'dart:math';

import 'package:cryptography/cryptography.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';

const _keyEntry = 'device_data_key';
const _keyLength = 32;

/// The AES-256 key that seals what the device stores (SPEC 10), kept in the OS secret store
/// and made there on first start.
Future<SecretKey> loadOrCreateDeviceDataKey(FlutterSecureStorage storage, {required Random random}) async {
  final stored = await storage.read(key: _keyEntry);
  if (stored != null) return SecretKey(base64Decode(stored));
  final bytes = List<int>.generate(_keyLength, (_) => random.nextInt(256));
  await storage.write(key: _keyEntry, value: base64Encode(bytes));
  return SecretKey(bytes);
}
