import '../json/json_pointer.dart';

const _statePointer = r'$state';
const _itemPointer = r'$item';
const _bindStatePointer = r'$bindState';

/// What `$state` and `$item` pointers read from while one element is built: the screen's
/// shown state, and inside a List template the item being repeated.
class Bindings {
  const Bindings({required this.state, this.item});

  final Object? state;
  final Object? item;

  Bindings withItem(Object? item) => Bindings(state: state, item: item);
}

/// [value] with every `{"$state": p}`, `{"$bindState": p}` and `{"$item": p}` replaced by
/// what the pointer names, at any depth; a pointer to nothing reads as null.
Object? resolveBound(Object? value, Bindings bindings) {
  if (value is List) return [for (final member in value) resolveBound(member, bindings)];
  if (value is! Map) return value;
  if (value.length == 1) {
    final MapEntry(:key, value: pointer) = value.entries.single;
    if (pointer is String) {
      switch (key) {
        case _statePointer || _bindStatePointer:
          return readPointerOrNull(bindings.state, pointer);
        case _itemPointer:
          return readPointerOrNull(bindings.item, pointer);
      }
    }
  }
  return <String, dynamic>{
    for (final MapEntry(:key, value: member) in value.entries) key as String: resolveBound(member, bindings),
  };
}

/// The state pointer an input writes to, when its prop is `{"$bindState": p}`.
String? bindStatePointer(Object? prop) {
  if (prop is! Map || prop.length != 1) return null;
  final pointer = prop[_bindStatePointer];
  return pointer is String ? pointer : null;
}
