import 'package:flutter/widgets.dart';

import 'tokens.g.dart';

/// Gives every component below it the colours of the light or dark theme.
class AioTheme extends InheritedWidget {
  const AioTheme({super.key, required this.colours, required super.child});

  final AioColours colours;

  static AioColours of(BuildContext context) {
    final theme = context.dependOnInheritedWidgetOfExactType<AioTheme>();
    assert(theme != null, 'no AioTheme above this widget');
    return theme!.colours;
  }

  @override
  bool updateShouldNotify(AioTheme old) => old.colours != colours;
}

/// The page behind every screen: the background gradient of the theme.
class AioPage extends StatelessWidget {
  const AioPage({super.key, required this.child});

  final Widget child;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return DecoratedBox(
      decoration: BoxDecoration(
        gradient: LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [colours.backgroundTop, colours.backgroundBottom],
        ),
      ),
      child: DefaultTextStyle(
        style: AioType.s14Regular.copyWith(color: colours.text),
        child: child,
      ),
    );
  }
}
