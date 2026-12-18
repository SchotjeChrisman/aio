import 'package:flutter/widgets.dart';

import '../design/theme.dart';

const focusRingWidth = 2.0;

/// The keyboard focus mark of the design: a 2 unit accent edge just outside the
/// component, with the component's fill running under it. Drawn outside the layout, so
/// focus never moves anything.
class FocusRing extends StatelessWidget {
  const FocusRing({super.key, required this.focused, required this.radius, this.fill, required this.child});

  final bool focused;

  /// The component's own corner radius; the ring's is wider by its width.
  final double radius;
  final Color? fill;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    if (!focused) return child;
    final colours = AioTheme.of(context);
    return Stack(
      clipBehavior: Clip.none,
      children: [
        Positioned.fill(
          left: -focusRingWidth,
          top: -focusRingWidth,
          right: -focusRingWidth,
          bottom: -focusRingWidth,
          child: DecoratedBox(
            decoration: BoxDecoration(
              color: fill,
              borderRadius: BorderRadius.circular(radius + focusRingWidth),
              border: Border.all(color: colours.accent, width: focusRingWidth),
            ),
          ),
        ),
        child,
      ],
    );
  }
}
