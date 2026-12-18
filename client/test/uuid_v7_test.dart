import 'dart:math';

import 'package:aio_client/link/uuid_v7.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  final uuid = RegExp(r'^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$');

  test('has the UUIDv7 form: version 7, variant 10', () {
    final random = Random(1);
    for (var count = 0; count < 200; count++) {
      expect(uuidV7(now: DateTime.now(), random: random), matches(uuid));
    }
  });

  test('starts with the Unix milliseconds, so later ids sort later', () {
    final at = DateTime.fromMillisecondsSinceEpoch(0x0193_1234_5678, isUtc: true);
    final id = uuidV7(now: at, random: Random(2));
    expect(id.replaceAll('-', '').substring(0, 12), '019312345678');
    final later = uuidV7(now: at.add(const Duration(milliseconds: 1)), random: Random(3));
    expect(later.compareTo(id), greaterThan(0));
  });

  test('differs between calls in the same millisecond', () {
    final now = DateTime.now();
    final random = Random.secure();
    final ids = {for (var count = 0; count < 1000; count++) uuidV7(now: now, random: random)};
    expect(ids, hasLength(1000));
  });
}
