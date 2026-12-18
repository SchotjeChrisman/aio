import 'dart:convert';

import 'package:aio_client/json/json_patch.dart';
import 'package:flutter_test/flutter_test.dart';

/// Applies [patch] to [document], both written as RFC 6902 writes them.
Object? patched(String document, String patch) =>
    applyJsonPatch(jsonDecode(document), jsonDecode(patch) as List<Object?>);

void expectPatch(String document, String patch, String expected) =>
    expect(jsonEquals(patched(document, patch), jsonDecode(expected)), isTrue, reason: patch);

void expectFails(String document, String patch) =>
    expect(() => patched(document, patch), throwsA(isA<JsonPatchFailed>()), reason: patch);

void main() {
  group('RFC 6902 appendix A', () {
    test('A.1 adding an object member', () {
      expectPatch('{"foo": "bar"}', '[{"op": "add", "path": "/baz", "value": "qux"}]', '{"baz": "qux", "foo": "bar"}');
    });

    test('A.2 adding an array element', () {
      expectPatch(
        '{"foo": ["bar", "baz"]}',
        '[{"op": "add", "path": "/foo/1", "value": "qux"}]',
        '{"foo": ["bar", "qux", "baz"]}',
      );
    });

    test('A.3 removing an object member', () {
      expectPatch('{"baz": "qux", "foo": "bar"}', '[{"op": "remove", "path": "/baz"}]', '{"foo": "bar"}');
    });

    test('A.4 removing an array element', () {
      expectPatch('{"foo": ["bar", "qux", "baz"]}', '[{"op": "remove", "path": "/foo/1"}]', '{"foo": ["bar", "baz"]}');
    });

    test('A.5 replacing a value', () {
      expectPatch(
        '{"baz": "qux", "foo": "bar"}',
        '[{"op": "replace", "path": "/baz", "value": "boo"}]',
        '{"baz": "boo", "foo": "bar"}',
      );
    });

    test('A.6 moving a value', () {
      expectPatch(
        '{"foo": {"bar": "baz", "waldo": "fred"}, "qux": {"corge": "grault"}}',
        '[{"op": "move", "from": "/foo/waldo", "path": "/qux/thud"}]',
        '{"foo": {"bar": "baz"}, "qux": {"corge": "grault", "thud": "fred"}}',
      );
    });

    test('A.7 moving an array element', () {
      expectPatch(
        '{"foo": ["all", "grass", "cows", "eat"]}',
        '[{"op": "move", "from": "/foo/1", "path": "/foo/3"}]',
        '{"foo": ["all", "cows", "eat", "grass"]}',
      );
    });

    test('A.8 testing a value: success', () {
      expectPatch(
        '{"baz": "qux", "foo": ["a", 2, "c"]}',
        '[{"op": "test", "path": "/baz", "value": "qux"}, {"op": "test", "path": "/foo/1", "value": 2}]',
        '{"baz": "qux", "foo": ["a", 2, "c"]}',
      );
    });

    test('A.9 testing a value: error', () {
      expectFails('{"baz": "qux"}', '[{"op": "test", "path": "/baz", "value": "bar"}]');
    });

    test('A.10 adding a nested member object', () {
      expectPatch(
        '{"foo": "bar"}',
        '[{"op": "add", "path": "/child", "value": {"grandchild": {}}}]',
        '{"foo": "bar", "child": {"grandchild": {}}}',
      );
    });

    test('A.11 ignoring unrecognized elements', () {
      expectPatch(
        '{"foo": "bar"}',
        '[{"op": "add", "path": "/baz", "value": "qux", "xyz": 123}]',
        '{"foo": "bar", "baz": "qux"}',
      );
    });

    test('A.12 adding to a nonexistent target', () {
      expectFails('{"foo": "bar"}', '[{"op": "add", "path": "/baz/bat", "value": "qux"}]');
    });

    test('A.13 invalid patch document: the duplicate "op" reads as its last value, a remove of nothing', () {
      expectFails('{"foo": "bar"}', '[{"op": "add", "path": "/baz", "value": "qux", "op": "remove"}]');
    });

    test('A.14 ~ escape ordering', () {
      expectPatch(
        '{"/": 9, "~1": 10}',
        '[{"op": "test", "path": "/~01", "value": 10}]',
        '{"/": 9, "~1": 10}',
      );
    });

    test('A.15 comparing strings and numbers', () {
      expectFails('{"/": 9, "~1": 10}', '[{"op": "test", "path": "/~01", "value": "10"}]');
    });

    test('A.16 adding an array value', () {
      expectPatch(
        '{"foo": ["bar"]}',
        '[{"op": "add", "path": "/foo/-", "value": ["abc", "def"]}]',
        '{"foo": ["bar", ["abc", "def"]]}',
      );
    });
  });

  test('copy duplicates a value without sharing it', () {
    final result = patched('{"a": {"b": 1}}', '[{"op": "copy", "from": "/a", "path": "/c"}, {"op": "replace", "path": "/c/b", "value": 2}]');
    expect(jsonEquals(result, jsonDecode('{"a": {"b": 1}, "c": {"b": 2}}')), isTrue);
  });

  test('a patch that fails part way leaves the document as it was', () {
    final document = jsonDecode('{"a": 1}');
    final patch = jsonDecode('[{"op": "replace", "path": "/a", "value": 2}, {"op": "remove", "path": "/missing"}]');
    expect(() => applyJsonPatch(document, patch as List<Object?>), throwsA(isA<JsonPatchFailed>()));
    expect(document, {'a': 1});
  });

  test('refuses moves into a child of the value, indexes with leading zeros, and unknown operations', () {
    expectFails('{"a": {"b": 1}}', '[{"op": "move", "from": "/a", "path": "/a/c"}]');
    expectFails('{"a": [1, 2]}', '[{"op": "remove", "path": "/a/01"}]');
    expectFails('{"a": [1, 2]}', '[{"op": "add", "path": "/a/3", "value": 3}]');
    expectFails('{"a": 1}', '[{"op": "merge", "path": "/a", "value": 2}]');
  });

  test('replacing the root replaces the whole document', () {
    expectPatch('{"a": 1}', '[{"op": "replace", "path": "", "value": [1]}]', '[1]');
  });
}
