/// The few DER (X.690) encodings a self-signed Ed25519 certificate needs.
library;

import 'dart:convert';

List<int> derSequence(List<List<int>> members) => _tagged(0x30, members.expand((member) => member).toList());

List<int> derSet(List<List<int>> members) => _tagged(0x31, members.expand((member) => member).toList());

/// An explicit context tag, as `[0]` around a certificate's version.
List<int> derExplicit(int tagNumber, List<int> content) => _tagged(0xa0 | tagNumber, content);

List<int> derBoolean(bool value) => [0x01, 0x01, value ? 0xff : 0x00];

/// A non-negative integer from its big-endian bytes, with the zero byte DER needs when the
/// top bit is set and without leading zeros it forbids.
List<int> derUnsignedInteger(List<int> bigEndian) {
  var start = 0;
  while (start < bigEndian.length - 1 && bigEndian[start] == 0) {
    start++;
  }
  final digits = bigEndian.sublist(start);
  return _tagged(0x02, [if (digits.isEmpty || digits.first >= 0x80) 0x00, ...digits]);
}

List<int> derSmallInteger(int value) {
  assert(value >= 0 && value < 0x80, 'only one-byte integers are written');
  return [0x02, 0x01, value];
}

/// An object identifier from its dotted form, such as "1.3.101.112".
List<int> derObjectIdentifier(String dotted) {
  final arcs = dotted.split('.').map(int.parse).toList();
  final content = <int>[40 * arcs[0] + arcs[1]];
  for (final arc in arcs.skip(2)) {
    content.addAll(_base128(arc));
  }
  return _tagged(0x06, content);
}

/// A bit string of whole bytes.
List<int> derBitString(List<int> bytes, {int unusedBits = 0}) => _tagged(0x03, [unusedBits, ...bytes]);

List<int> derOctetString(List<int> bytes) => _tagged(0x04, bytes);

List<int> derUtf8String(String text) => _tagged(0x0c, utf8.encode(text));

/// RFC 5280 4.1.2.5: UTCTime through 2049, GeneralizedTime from 2050, always in UTC to
/// the second.
List<int> derTime(DateTime time) {
  final utc = time.toUtc();
  String two(int value) => value.toString().padLeft(2, '0');
  final rest = '${two(utc.month)}${two(utc.day)}${two(utc.hour)}${two(utc.minute)}${two(utc.second)}Z';
  if (utc.year < 2050) return _tagged(0x17, ascii.encode('${two(utc.year % 100)}$rest'));
  return _tagged(0x18, ascii.encode('${utc.year.toString().padLeft(4, '0')}$rest'));
}

List<int> _tagged(int tag, List<int> content) => [tag, ..._length(content.length), ...content];

List<int> _length(int length) {
  if (length < 0x80) return [length];
  final bytes = <int>[];
  for (var rest = length; rest > 0; rest >>= 8) {
    bytes.insert(0, rest & 0xff);
  }
  return [0x80 | bytes.length, ...bytes];
}

List<int> _base128(int value) {
  final bytes = <int>[value & 0x7f];
  for (var rest = value >> 7; rest > 0; rest >>= 7) {
    bytes.insert(0, 0x80 | (rest & 0x7f));
  }
  return bytes;
}
