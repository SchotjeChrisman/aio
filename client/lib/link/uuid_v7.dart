import 'dart:math';

/// A UUIDv7 (RFC 9562): 48 bits of Unix milliseconds, the version, 74 random bits and the
/// variant, written as 8-4-4-4-12 lower-case hex. Ids made later sort later, which keeps
/// the runner's action table in insertion order.
String uuidV7({required DateTime now, required Random random}) {
  final bytes = List<int>.generate(16, (_) => random.nextInt(256));
  final milliseconds = now.millisecondsSinceEpoch;
  for (var index = 0; index < 6; index++) {
    bytes[index] = (milliseconds >> (8 * (5 - index))) & 0xff;
  }
  bytes[6] = 0x70 | (bytes[6] & 0x0f);
  bytes[8] = 0x80 | (bytes[8] & 0x3f);
  final hex = bytes.map((byte) => byte.toRadixString(16).padLeft(2, '0')).join();
  return '${hex.substring(0, 8)}-${hex.substring(8, 12)}-${hex.substring(12, 16)}-'
      '${hex.substring(16, 20)}-${hex.substring(20)}';
}
