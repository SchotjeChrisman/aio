import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _separatorSize = 14.0;

/// The places from the app down to this one: the earlier ones muted and pressable, the
/// current one as the title, cut short when the row runs out.
class AioBreadcrumbs extends StatelessWidget {
  const AioBreadcrumbs(this.props, {super.key, this.onOpen});

  final BreadcrumbsProps props;

  /// Gets the index in the trail of the earlier place pressed.
  final ValueChanged<int>? onOpen;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final trail = props.trail;
    if (trail.isEmpty) return const SizedBox.shrink();
    return Row(
      spacing: AioSpace.s4,
      children: [
        for (var index = 0; index < trail.length - 1; index++) ...[
          _EarlierPlace(trail[index], onPress: onOpen == null ? null : () => onOpen!(index)),
          AioIcon('crumb-separator', size: _separatorSize, colour: colours.muted),
        ],
        Expanded(
          child: Text(
            trail.last,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: AioType.s15Bold.copyWith(color: colours.text),
          ),
        ),
      ],
    );
  }
}

class _EarlierPlace extends StatelessWidget {
  const _EarlierPlace(this.name, {this.onPress});

  final String name;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Pressable(
      onPress: onPress,
      semanticLabel: name,
      builder: (context, states) => FocusRing(
        focused: states.contains(WidgetState.focused),
        radius: AioRadius.s4,
        child: Text(name, style: AioType.s14Regular.copyWith(color: colours.muted)),
      ),
    );
  }
}
