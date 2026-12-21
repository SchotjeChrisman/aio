/// After this, a waiting item says how old it is and is sent only once the user agrees
/// (SPEC 7.3).
const staleAfter = Duration(hours: 24);

bool isStale(DateTime madeAt, DateTime now) => now.difference(madeAt) > staleAfter;

/// "waiting to send", "waiting since yesterday", "waiting 3 days".
String waitingText(DateTime madeAt, DateTime now) {
  if (!isStale(madeAt, now)) return 'waiting to send';
  final days = now.difference(madeAt).inDays;
  return days < 2 ? 'waiting since yesterday' : 'waiting $days days';
}

/// "Send 3 waiting items from yesterday?" for [count] items, the oldest made at [oldest].
String staleItemsQuestion(int count, DateTime oldest, DateTime now) {
  final items = count == 1 ? '1 waiting item' : '$count waiting items';
  final days = now.difference(oldest).inDays;
  final when = days < 2 ? 'yesterday' : '$days days ago';
  return 'Send $items from $when?';
}
