import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

/// The top of the home screen: the greeting and today's date under it.
class AioGreeting extends StatelessWidget {
  const AioGreeting(this.props, {super.key});

  final GreetingProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AioSpace.s4,
      children: [
        Semantics(
          header: true,
          child: Text(props.greeting, style: AioType.s26Bold.copyWith(color: colours.text)),
        ),
        Text(props.date, style: AioType.s13Regular.copyWith(color: colours.muted)),
      ],
    );
  }
}
