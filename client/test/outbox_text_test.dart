import 'package:aio_client/outbox/outbox_age.dart';
import 'package:aio_client/protocol/catalog.g.dart';
import 'package:aio_client/screen/recipient_suggestions.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  final now = DateTime.utc(2026, 12, 21, 12);

  test('a waiting item says its age once it is older than a day', () {
    expect(waitingText(now.subtract(const Duration(hours: 23)), now), 'waiting to send');
    expect(waitingText(now.subtract(const Duration(hours: 25)), now), 'waiting since yesterday');
    expect(waitingText(now.subtract(const Duration(days: 3, hours: 1)), now), 'waiting 3 days');
  });

  test('the question names how many items and the oldest one\'s age', () {
    expect(staleItemsQuestion(3, now.subtract(const Duration(hours: 30)), now), 'Send 3 waiting items from yesterday?');
    expect(staleItemsQuestion(1, now.subtract(const Duration(days: 4)), now), 'Send 1 waiting item from 4 days ago?');
  });

  group('recipient suggestions', () {
    final known = [
      Person(name: 'Mara Lind', address: 'mara@lind.example'),
      Person(name: 'Tom Becker', address: 'tom@becker.example'),
      Person(name: 'Martin', address: 'martin@example.org'),
    ];

    test('nothing while nothing is typed', () {
      expect(recipientSuggestions(typed: ' ', known: known, chosen: const []), isEmpty);
    });

    test('names and addresses that hold what is typed, without the chosen ones', () {
      final shown = recipientSuggestions(typed: 'MAR', known: known, chosen: [known[0]]);
      expect(shown.map((person) => person.name), ['Martin']);
    });

    test('a typed address comes first, unless someone known has it', () {
      final shown = recipientSuggestions(typed: 'mar@new.example', known: known, chosen: const []);
      expect(shown.map((person) => person.address), ['mar@new.example']);
      final knownOne = recipientSuggestions(typed: 'tom@becker.example', known: known, chosen: const []);
      expect(knownOne.map((person) => person.name), ['Tom Becker']);
      expect(recipientSuggestions(typed: 'not an address', known: known, chosen: const []), isEmpty);
    });
  });
}
