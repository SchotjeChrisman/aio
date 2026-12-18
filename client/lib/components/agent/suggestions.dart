import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _introMaxLines = 2;
const _rowVerticalPadding = 9.0;
const _openIconSize = 14.0;

/// Questions to start from; picking one writes it to `value` and sends `change`.
class AioSuggestions extends StatelessWidget {
  const AioSuggestions(this.props, {super.key, this.onChange});

  final SuggestionsProps props;
  final ValueChanged<String>? onChange;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final onChange = this.onChange;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AioSpace.s8,
      children: [
        Text(
          props.intro,
          maxLines: _introMaxLines,
          overflow: TextOverflow.ellipsis,
          style: AioType.s13Regular.copyWith(color: colours.muted),
        ),
        for (final item in props.items) _Suggestion(item, onPress: onChange == null ? null : () => onChange(item)),
      ],
    );
  }
}

class _Suggestion extends StatelessWidget {
  const _Suggestion(this.text, {this.onPress});

  final String text;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Pressable(
      onPress: onPress,
      semanticLabel: text,
      builder: (context, states) {
        final fill = states.contains(WidgetState.pressed) ? colours.tint : colours.surface;
        final focused = states.contains(WidgetState.focused);
        return FocusRing(
          focused: focused,
          radius: AioRadius.s8,
          fill: fill,
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: AioSpace.s12, vertical: _rowVerticalPadding),
            decoration: BoxDecoration(
              color: fill,
              borderRadius: BorderRadius.circular(AioRadius.s8),
              border: focused ? null : Border.all(color: colours.line),
            ),
            child: Row(
              spacing: AioSpace.s8,
              children: [
                Expanded(
                  child: Text(
                    text,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: AioType.s13Regular.copyWith(color: colours.text),
                  ),
                ),
                AioIcon('open', size: _openIconSize, colour: colours.muted),
              ],
            ),
          ),
        );
      },
    );
  }
}
