import 'dart:io';

import 'package:aio_client/outbox/outbox_item.dart';
import 'package:aio_client/outbox/outbox_store.dart';
import 'package:cryptography/cryptography.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sqlite3/sqlite3.dart';

const _subject = 'Secret dinner plans at the harbour';

OutboxItem _item(String id, {OutboxState state = OutboxState.waiting}) => OutboxItem(
  id: id,
  screen: 'mail/thread/1',
  action: 'mail.send',
  params: {
    'to': [
      {'name': 'Mara Lind', 'address': 'mara@lind.example'},
    ],
    'subject': _subject,
    'text': 'See you at 20:00.',
  },
  madeAt: DateTime.utc(2026, 12, 21, 9, 30),
  state: state,
);

SecretKey _key(int fill) => SecretKey(List<int>.filled(32, fill));

void main() {
  late Directory folder;
  late String path;

  setUp(() {
    folder = Directory.systemTemp.createTempSync('aio-outbox-');
    path = '${folder.path}/outbox.sqlite';
  });
  tearDown(() => folder.deleteSync(recursive: true));

  test('items survive a reopen and leave when deleted', () async {
    final store = SqliteOutboxStore.open(path, _key(1));
    await store.save(_item('0193-a'));
    await store.save(_item('0193-b'));
    await store.save(_item('0193-a', state: OutboxState.unknown));
    await store.delete('0193-b');
    store.close();

    final reopened = SqliteOutboxStore.open(path, _key(1));
    final items = await reopened.load();
    reopened.close();
    expect(items.map((item) => (item.id, item.state)), [('0193-a', OutboxState.unknown)]);
    expect(items.single.params['subject'], _subject);
    expect(items.single.madeAt, DateTime.utc(2026, 12, 21, 9, 30));
  });

  test('no plain text of an item reaches the files', () async {
    final store = SqliteOutboxStore.open(path, _key(1));
    await store.save(_item('0193-a'));
    // Read before closing as well, so what sits in the write-ahead log counts too.
    final files = folder.listSync().whereType<File>().toList();
    expect(files, isNotEmpty);
    for (final file in files) {
      final text = String.fromCharCodes(file.readAsBytesSync());
      for (final secret in [_subject, 'mara@lind.example', 'See you at 20:00', 'mail.send', 'mail/thread/1']) {
        expect(text.contains(secret), isFalse, reason: '"$secret" is readable in ${file.path}');
      }
    }
    store.close();
  });

  test('another key cannot open the items', () async {
    final store = SqliteOutboxStore.open(path, _key(1));
    await store.save(_item('0193-a'));
    store.close();
    final stranger = SqliteOutboxStore.open(path, _key(2));
    await expectLater(stranger.load(), throwsA(isA<SecretBoxAuthenticationError>()));
    stranger.close();
  });

  test('a sealed item moved under another id does not open', () async {
    final store = SqliteOutboxStore.open(path, _key(1));
    await store.save(_item('0193-a'));
    store.close();
    final database = sqlite3.open(path);
    database.execute("UPDATE outbox SET id = '0193-z'");
    database.close();
    final reopened = SqliteOutboxStore.open(path, _key(1));
    await expectLater(reopened.load(), throwsA(isA<SecretBoxAuthenticationError>()));
    reopened.close();
  });
}
