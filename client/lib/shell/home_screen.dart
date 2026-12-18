import 'package:flutter/widgets.dart';

import '../components/inputs/calendar_names.dart';
import '../components/shell/greeting.dart';
import '../components/shell/header.dart';
import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../protocol/catalog.g.dart';

/// The approved desktop Home's column width: the eight suggested tiles in one row.
const _columnWidth = 600.0;
const _columnPadding = EdgeInsets.fromLTRB(AioSpace.s24, 40, AioSpace.s24, AioSpace.s24);
const _afternoonFrom = 12;
const _eveningFrom = 18;
const homeAppToCome = 'Widgets and suggested apps come with the Home app.';

/// Home in milestone 1, drawn like the approved Home: the greeting and today's date, and in
/// place of the widgets a line saying the Home app brings them.
class HomeScreen extends StatelessWidget {
  const HomeScreen({super.key});

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final now = DateTime.now();
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        AioHeader(HeaderProps(place: HeaderPlace.DESKTOP, title: 'Home')),
        Expanded(
          child: SingleChildScrollView(
            padding: _columnPadding,
            child: Center(
              child: ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: _columnWidth),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  spacing: AioSpace.s16,
                  children: [
                    AioGreeting(GreetingProps(greeting: greetingAt(now), date: dateLine(now))),
                    Text(homeAppToCome, style: AioType.s14Regular.copyWith(color: colours.muted)),
                  ],
                ),
              ),
            ),
          ),
        ),
      ],
    );
  }
}

String greetingAt(DateTime time) {
  if (time.hour < _afternoonFrom) return 'Good morning';
  if (time.hour < _eveningFrom) return 'Good afternoon';
  return 'Good evening';
}

/// "Monday 14 December", as the approved Home writes it.
String dateLine(DateTime day) => '${weekdayNames[day.weekday - 1]} ${day.day} ${monthNames[day.month - 1]}';
