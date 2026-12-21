import '../protocol/catalog.g.dart';

const _shownSuggestions = 5;
final _mailAddress = RegExp(r'^[^\s@]+@[^\s@]+\.[^\s@]+$');

/// What a Recipients field offers while the user types: the known people whose name or
/// address holds [typed], and first of all [typed] itself when it is a mail address, so an
/// address nobody wrote to before can be picked too. Nothing while nothing is typed; never
/// someone already [chosen].
List<Person> recipientSuggestions({required String typed, required List<Person> known, required List<Person> chosen}) {
  final query = typed.trim().toLowerCase();
  if (query.isEmpty) return const [];
  final taken = {for (final person in chosen) ?person.address?.toLowerCase()};
  final matches = [
    for (final person in known)
      if (!taken.contains(person.address?.toLowerCase()) &&
          (person.name.toLowerCase().contains(query) || (person.address?.toLowerCase().contains(query) ?? false)))
        person,
  ].take(_shownSuggestions).toList();
  final isNewAddress =
      _mailAddress.hasMatch(query) &&
      !taken.contains(query) &&
      !matches.any((person) => person.address?.toLowerCase() == query);
  return [if (isNewAddress) Person(name: typed.trim(), address: typed.trim()), ...matches];
}
