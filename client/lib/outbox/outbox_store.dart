import 'dart:convert';

import 'package:cryptography/cryptography.dart';
import 'package:sqlite3/sqlite3.dart';

import 'outbox_item.dart';

/// Where the outbox lives between starts.
abstract interface class OutboxStore {
  /// Every stored item, oldest first.
  Future<List<OutboxItem>> load();

  /// Stores [item], replacing the one with its id.
  Future<void> save(OutboxItem item);

  Future<void> delete(String id);
}

/// Kept in memory only: for tests, and for a device whose store cannot be opened.
class MemoryOutboxStore implements OutboxStore {
  final _items = <String, OutboxItem>{};

  @override
  Future<List<OutboxItem>> load() async => _items.values.toList();

  @override
  Future<void> save(OutboxItem item) async => _items[item.id] = item;

  @override
  Future<void> delete(String id) async => _items.remove(id);
}

/// A SQLite file whose rows are AES-GCM sealed with the device key (SPEC 10): only the
/// action id is plain, and it is bound to its row as associated data, so a sealed row moved
/// under another id does not open.
class SqliteOutboxStore implements OutboxStore {
  SqliteOutboxStore._(this._database, this._key);

  /// Opens or creates the file at [path].
  factory SqliteOutboxStore.open(String path, SecretKey key) {
    final database = sqlite3.open(path);
    database.execute('PRAGMA journal_mode = WAL');
    database.execute('CREATE TABLE IF NOT EXISTS outbox (id TEXT PRIMARY KEY, sealed BLOB NOT NULL)');
    return SqliteOutboxStore._(database, key);
  }

  static final _cipher = AesGcm.with256bits();

  final Database _database;
  final SecretKey _key;

  @override
  Future<List<OutboxItem>> load() async {
    final rows = _database.select('SELECT id, sealed FROM outbox ORDER BY id');
    return [for (final row in rows) await _open(row['id'] as String, row['sealed'] as List<int>)];
  }

  @override
  Future<void> save(OutboxItem item) async {
    final box = await _cipher.encrypt(
      utf8.encode(jsonEncode(item.toJson())),
      secretKey: _key,
      aad: utf8.encode(item.id),
    );
    _database.execute('INSERT OR REPLACE INTO outbox (id, sealed) VALUES (?, ?)', [item.id, box.concatenation()]);
  }

  @override
  Future<void> delete(String id) async => _database.execute('DELETE FROM outbox WHERE id = ?', [id]);

  void close() => _database.close();

  Future<OutboxItem> _open(String id, List<int> sealed) async {
    final box = SecretBox.fromConcatenation(
      sealed,
      nonceLength: _cipher.nonceLength,
      macLength: _cipher.macAlgorithm.macLength,
    );
    final clear = await _cipher.decrypt(box, secretKey: _key, aad: utf8.encode(id));
    return OutboxItem.fromJson(jsonDecode(utf8.decode(clear)) as Map<String, dynamic>);
  }
}
