import 'package:aio_client/shell/home_screen.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('greets by the time of day', () {
    expect(greetingAt(DateTime(2026, 12, 14, 11, 59)), 'Good morning');
    expect(greetingAt(DateTime(2026, 12, 14, 12)), 'Good afternoon');
    expect(greetingAt(DateTime(2026, 12, 14, 18)), 'Good evening');
  });

  test('writes the date as the approved Home does', () {
    expect(dateLine(DateTime(2026, 12, 14)), 'Monday 14 December');
    expect(dateLine(DateTime(2027, 1, 3)), 'Sunday 3 January');
  });
}
