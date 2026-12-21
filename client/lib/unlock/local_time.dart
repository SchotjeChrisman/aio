/// Times from the unlock service (UTC) on this device's clock.
library;

String _two(int value) => value.toString().padLeft(2, '0');

/// As 14:05.
String localClockTime(DateTime time) {
  final local = time.toLocal();
  return '${_two(local.hour)}:${_two(local.minute)}';
}

/// As 2026-12-21 14:05.
String localDateTime(DateTime time) {
  final local = time.toLocal();
  return '${local.year}-${_two(local.month)}-${_two(local.day)} ${localClockTime(time)}';
}
