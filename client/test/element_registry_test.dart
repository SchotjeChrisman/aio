import 'dart:io';

import 'package:aio_client/screen/element_builders.dart';
import 'package:flutter_test/flutter_test.dart';

/// The element types of catalog 1 as the protocol crate's `Component` enum names them.
List<String> protocolElementTypes() {
  final source = File('../protocol/src/catalog/mod.rs').readAsStringSync();
  final body = source.split('pub enum Component {')[1].split('\n}')[0];
  return RegExp(r'^\s*(\w+)\(', multiLine: true).allMatches(body).map((match) => match.group(1)!).toList();
}

void main() {
  test('draws every element type of catalog 1, and no other', () {
    final types = protocolElementTypes();
    expect(types, hasLength(78));
    expect(elementBuilders.keys.toSet(), types.toSet());
  });
}
