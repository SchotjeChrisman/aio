import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

/// A figure with its label above and its detail below: "Open tasks: 7 of 12, 2 due this week".
class AioMetric extends StatelessWidget {
  const AioMetric(this.props, {super.key});

  final MetricProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final of = props.of;
    final detail = props.detail;
    final muted = AioType.s12Regular.copyWith(color: colours.muted);
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AioSpace.s4,
      children: [
        Text(props.label, style: AioType.s12SemiBold.copyWith(color: colours.muted)),
        Row(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.baseline,
          textBaseline: TextBaseline.alphabetic,
          spacing: AioSpace.s6,
          children: [
            Text(
              props.value,
              style: AioType.s28Bold.copyWith(color: (props.due ?? false) ? colours.due : colours.text),
            ),
            if (of != null) Text(of, style: muted),
          ],
        ),
        if (detail != null) Text(detail, style: muted),
      ],
    );
  }
}
