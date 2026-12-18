/// RFC 6902 JSON Patch over decoded JSON. A patch applies whole or not at all: the
/// operations run on a copy, and any failure throws [JsonPatchFailed] and leaves the
/// input untouched.
library;

import 'package:flutter/foundation.dart';

import 'json_pointer.dart';

Object? applyJsonPatch(Object? document, List<Object?> operations) {
  var result = deepCopyJson(document);
  for (final operation in operations) {
    if (operation is! Map) throw JsonPatchFailed('an operation is not an object');
    result = _applyOperation(result, operation);
  }
  return result;
}

Object? deepCopyJson(Object? value) => switch (value) {
  Map() => <String, dynamic>{for (final entry in value.entries) entry.key as String: deepCopyJson(entry.value)},
  List() => <dynamic>[for (final item in value) deepCopyJson(item)],
  _ => value,
};

/// JSON equality: objects by members whatever their order, arrays in order, numbers by
/// value (so 1 equals 1.0).
bool jsonEquals(Object? a, Object? b) {
  if (a is Map && b is Map) {
    if (a.length != b.length) return false;
    return a.keys.every((key) => b.containsKey(key) && jsonEquals(a[key], b[key]));
  }
  if (a is List && b is List) {
    if (a.length != b.length) return false;
    for (var index = 0; index < a.length; index++) {
      if (!jsonEquals(a[index], b[index])) return false;
    }
    return true;
  }
  return a == b;
}

Object? _applyOperation(Object? document, Map operation) {
  final path = _member(operation, 'path');
  switch (operation['op']) {
    case 'add':
      return _add(document, path, deepCopyJson(_value(operation)));
    case 'remove':
      return _remove(document, path).document;
    case 'replace':
      final removed = _remove(document, path);
      return _add(removed.document, path, deepCopyJson(_value(operation)));
    case 'move':
      final from = _member(operation, 'from');
      if (path.startsWith('$from/')) throw JsonPatchFailed('cannot move "$from" into its own child "$path"');
      final removed = _remove(document, from);
      return _add(removed.document, path, removed.value);
    case 'copy':
      final value = _read(document, _member(operation, 'from'));
      return _add(document, path, deepCopyJson(value));
    case 'test':
      if (!jsonEquals(_read(document, path), _value(operation))) throw JsonPatchFailed('test failed at "$path"');
      return document;
    default:
      throw JsonPatchFailed('unknown operation "${operation['op']}"');
  }
}

String _member(Map operation, String name) {
  final value = operation[name];
  if (value is! String) throw JsonPatchFailed('operation lacks "$name"');
  return value;
}

Object? _value(Map operation) {
  if (!operation.containsKey('value')) throw JsonPatchFailed('operation lacks "value"');
  return operation['value'];
}

Object? _read(Object? document, String pointer) {
  try {
    return readPointer(document, pointer);
  } on JsonPointerMissing catch (missing) {
    throw JsonPatchFailed(missing.toString());
  }
}

/// The container that holds the last token of [path], and that token.
(Object?, String) _parentOf(Object? document, String path) {
  final tokens = pointerTokens(path);
  var parent = document;
  for (final token in tokens.take(tokens.length - 1)) {
    try {
      parent = childOf(parent, token, path);
    } on JsonPointerMissing catch (missing) {
      throw JsonPatchFailed(missing.toString());
    }
  }
  return (parent, tokens.last);
}

Object? _add(Object? document, String path, Object? value) {
  if (path.isEmpty) return value;
  final (parent, token) = _parentOf(document, path);
  if (parent is Map) {
    parent[token] = value;
  } else if (parent is List) {
    final index = token == '-' ? parent.length : _index(token, parent.length, path);
    parent.insert(index, value);
  } else {
    throw JsonPatchFailed('no object or array to add "$path" to');
  }
  return document;
}

({Object? document, Object? value}) _remove(Object? document, String path) {
  if (path.isEmpty) return (document: null, value: document);
  final (parent, token) = _parentOf(document, path);
  if (parent is Map) {
    if (!parent.containsKey(token)) throw JsonPatchFailed('nothing to remove at "$path"');
    return (document: document, value: parent.remove(token));
  }
  if (parent is List) {
    return (document: document, value: parent.removeAt(_index(token, parent.length - 1, path)));
  }
  throw JsonPatchFailed('nothing to remove at "$path"');
}

int _index(String token, int highest, String path) {
  try {
    return arrayIndex(token, highest, path);
  } on JsonPointerMissing {
    throw JsonPatchFailed('"$token" is not an index the array at "$path" has');
  }
}

@immutable
class JsonPatchFailed implements Exception {
  const JsonPatchFailed(this.reason);

  final String reason;

  @override
  String toString() => 'JSON patch failed: $reason';
}
