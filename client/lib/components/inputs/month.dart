import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';
import 'calendar_names.dart';

const _padding = 12.0;
const _rowGap = 2.0;
const _headHeight = 32.0;
const _arrowIconSize = 16.0;
const _weekdayHeight = 24.0;
const _dayWidth = 36.0;
const _dayHeight = 36.0;
const _daysInWeek = 7;

/// A month's grid, weeks from Monday: the chosen day filled, days with something on them
/// edged. A day sends `change` with its ISO date; the arrows send `previous` and `next`.
class AioMonth extends StatelessWidget {
  const AioMonth(this.props, {super.key, this.onChange, this.onPrevious, this.onNext});

  final MonthProps props;
  final ValueChanged<String>? onChange;
  final VoidCallback? onPrevious;
  final VoidCallback? onNext;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final firstDay = DateTime.parse('${props.month}-01');
    final today = props.today;
    return Container(
      padding: const EdgeInsets.all(_padding),
      decoration: BoxDecoration(
        color: colours.surface,
        borderRadius: BorderRadius.circular(AioRadius.s10),
        border: Border.all(color: colours.line),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: _rowGap,
        children: [
          _head(colours, firstDay),
          Row(
            children: [
              for (final name in weekdayShortNames)
                Expanded(
                  child: SizedBox(
                    height: _weekdayHeight,
                    child: Center(
                      child: Text(name[0], style: AioType.s12SemiBold.copyWith(color: colours.muted)),
                    ),
                  ),
                ),
            ],
          ),
          for (final week in monthWeeks(firstDay))
            Row(
              children: [
                for (final date in week)
                  Expanded(
                    child: date == null ? const SizedBox(height: _dayHeight) : Center(child: _dayOf(date, today)),
                  ),
              ],
            ),
        ],
      ),
    );
  }

  Widget _head(AioColours colours, DateTime firstDay) {
    return SizedBox(
      height: _headHeight,
      child: Row(
        children: [
          Expanded(
            child: Text(
              '${monthNames[firstDay.month - 1]} ${firstDay.year}',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: AioType.s14Bold.copyWith(color: colours.text),
            ),
          ),
          _Arrow(icon: 'back', label: 'Previous month', onPress: onPrevious),
          _Arrow(icon: 'forward-in-history', label: 'Next month', onPress: onNext),
        ],
      ),
    );
  }

  Widget _dayOf(DateTime date, String? today) {
    final iso = isoDate(date);
    final onChange = this.onChange;
    return _Day(
      date,
      chosen: iso == props.value,
      isToday: iso == today,
      onPress: onChange == null ? null : () => onChange(iso),
    );
  }
}

class _Arrow extends StatelessWidget {
  const _Arrow({required this.icon, required this.label, this.onPress});

  final String icon;
  final String label;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Pressable(
      onPress: onPress,
      semanticLabel: label,
      builder: (context, states) => FocusRing(
        focused: states.contains(WidgetState.focused),
        radius: AioRadius.s8,
        child: Container(
          width: _headHeight,
          height: _headHeight,
          alignment: Alignment.center,
          decoration: BoxDecoration(
            color: states.contains(WidgetState.pressed) ? colours.tint : null,
            borderRadius: BorderRadius.circular(AioRadius.s8),
          ),
          child: AioIcon(icon, size: _arrowIconSize, colour: colours.muted),
        ),
      ),
    );
  }
}

class _Day extends StatelessWidget {
  const _Day(this.date, {required this.chosen, required this.isToday, this.onPress});

  final DateTime date;
  final bool chosen;
  final bool isToday;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final fill = chosen ? colours.accent : (isToday ? colours.surface : null);
    return Semantics(
      selected: chosen,
      child: Pressable(
        onPress: onPress,
        semanticLabel: '${date.day} ${monthNames[date.month - 1]}',
        builder: (context, states) => FocusRing(
          focused: states.contains(WidgetState.focused),
          radius: AioRadius.s8,
          fill: fill,
          child: Container(
            width: _dayWidth,
            height: _dayHeight,
            alignment: Alignment.center,
            decoration: BoxDecoration(
              color: fill,
              borderRadius: BorderRadius.circular(AioRadius.s8),
              border: isToday && !chosen ? Border.all(color: colours.line) : null,
            ),
            child: ExcludeSemantics(
              child: Text(
                '${date.day}',
                style: chosen
                    ? AioType.s13SemiBold.copyWith(color: colours.onAccent)
                    : AioType.s13Regular.copyWith(color: colours.text),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// The weeks of [firstDay]'s month, Monday first, with null for the days of the months
/// either side.
List<List<DateTime?>> monthWeeks(DateTime firstDay) {
  final dayCount = DateTime(firstDay.year, firstDay.month + 1, 0).day;
  final leading = firstDay.weekday - DateTime.monday;
  final cells = <DateTime?>[
    for (var blank = 0; blank < leading; blank++) null,
    for (var day = 1; day <= dayCount; day++) DateTime(firstDay.year, firstDay.month, day),
  ];
  while (cells.length % _daysInWeek != 0) {
    cells.add(null);
  }
  return [for (var start = 0; start < cells.length; start += _daysInWeek) cells.sublist(start, start + _daysInWeek)];
}

/// "2026-12-18".
String isoDate(DateTime date) =>
    '${date.year.toString().padLeft(4, '0')}-${date.month.toString().padLeft(2, '0')}-${date.day.toString().padLeft(2, '0')}';
