/// RFC 6901 JSON pointers over decoded JSON (maps, lists and plain values).
library;

/// The reference tokens of [pointer]: "" is the whole document, "/a~1b/0" is ["a/b", "0"].
List<String> pointerTokens(String pointer) {
  if (pointer.isEmpty) return const [];
  if (!pointer.startsWith('/')) throw FormatException('a JSON pointer starts with "/"', pointer);
  return pointer.substring(1).split('/').map((token) => token.replaceAll('~1', '/').replaceAll('~0', '~')).toList();
}

/// The value [pointer] names in [document], or [JsonPointerMissing] when nothing is there.
Object? readPointer(Object? document, String pointer) {
  var current = document;
  for (final token in pointerTokens(pointer)) {
    current = childOf(current, token, pointer);
  }
  return current;
}

/// The value [pointer] names, or null when it names nothing: what a screen shows for a
/// pointer into state that is not there (yet).
Object? readPointerOrNull(Object? document, String pointer) {
  try {
    return readPointer(document, pointer);
  } on JsonPointerMissing {
    return null;
  }
}

Object? childOf(Object? container, String token, String pointer) {
  if (container is Map) {
    if (!container.containsKey(token)) throw JsonPointerMissing(pointer);
    return container[token];
  }
  if (container is List) {
    final index = arrayIndex(token, container.length - 1, pointer);
    return container[index];
  }
  throw JsonPointerMissing(pointer);
}

/// The index [token] names in a list, at most [highest]. RFC 6901 allows only plain
/// decimals without leading zeros.
int arrayIndex(String token, int highest, String pointer) {
  final isDecimal = RegExp(r'^(0|[1-9][0-9]*)$').hasMatch(token);
  final index = isDecimal ? int.tryParse(token) : null;
  if (index == null || index > highest) throw JsonPointerMissing(pointer);
  return index;
}

class JsonPointerMissing implements Exception {
  JsonPointerMissing(this.pointer);

  final String pointer;

  @override
  String toString() => 'nothing at JSON pointer "$pointer"';
}
