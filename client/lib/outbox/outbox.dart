import 'dart:async';

import 'outbox_age.dart';
import 'outbox_item.dart';
import 'outbox_store.dart';

/// The queueable actions not answered yet (SPEC 7.3), in the order they were made, kept in
/// memory and written through to the store.
class Outbox {
  Outbox(this._store, {required this.onSaveFailed});

  final OutboxStore _store;

  /// Told when a write to the store failed: the item still waits in memory, but would not
  /// survive a restart.
  final void Function(Object error) onSaveFailed;

  final _items = <String, OutboxItem>{};

  /// Stale items the user agreed to send since the link last came up.
  final _agreed = <String>{};

  List<OutboxItem> get items => _items.values.toList();

  bool get isEmpty => _items.isEmpty;

  OutboxItem? operator [](String id) => _items[id];

  /// Reads what the store kept from an earlier run.
  Future<void> load() async {
    for (final item in await _store.load()) {
      _items[item.id] = item;
    }
  }

  void add(OutboxItem item) {
    _items[item.id] = item;
    _write(_store.save(item));
  }

  void markUnknown(String id) {
    final item = _items[id];
    if (item == null) return;
    add(item.withState(OutboxState.unknown));
  }

  OutboxItem? remove(String id) {
    final item = _items.remove(id);
    _agreed.remove(id);
    if (item != null) _write(_store.delete(id));
    return item;
  }

  /// Waiting items to send now: the fresh ones, and stale ones the user agreed to.
  List<OutboxItem> due(DateTime now) => [
    for (final item in _waiting)
      if (!isStale(item.madeAt, now) || _agreed.contains(item.id)) item,
  ];

  /// Waiting items older than [staleAfter] that wait for the user's yes.
  List<OutboxItem> held(DateTime now) => [
    for (final item in _waiting)
      if (isStale(item.madeAt, now) && !_agreed.contains(item.id)) item,
  ];

  void agree(Iterable<String> ids) => _agreed.addAll(ids);

  /// A new connection asks again about what is stale.
  void forgetAgreement() => _agreed.clear();

  Iterable<OutboxItem> get _waiting => _items.values.where((item) => item.state == OutboxState.waiting);

  void _write(Future<void> write) => unawaited(write.catchError(onSaveFailed));
}
