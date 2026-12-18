import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../basics/avatar.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _questionGap = 10.0;
const _choicePadding = EdgeInsets.fromLTRB(AioSpace.s4, AioSpace.s4, AioSpace.s10, AioSpace.s4);
const _avatarDiameter = 20.0;

/// The agent asking which person the user means; picking one sends `change` with the name.
class AioChoiceReply extends StatelessWidget {
  const AioChoiceReply(this.props, {super.key, this.onChange});

  final ChoiceReplyProps props;
  final ValueChanged<String>? onChange;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final onChange = this.onChange;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: _questionGap,
      children: [
        Text(
          props.question,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: AioType.s13Regular.copyWith(color: colours.text),
        ),
        Wrap(
          spacing: AioSpace.s6,
          runSpacing: AioSpace.s6,
          children: [
            for (final person in props.choices)
              _Choice(
                name: person.name,
                isPicked: person.name == props.value,
                onPress: onChange == null ? null : () => onChange(person.name),
              ),
          ],
        ),
      ],
    );
  }
}

class _Choice extends StatelessWidget {
  const _Choice({required this.name, required this.isPicked, this.onPress});

  final String name;
  final bool isPicked;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Semantics(
      selected: isPicked,
      child: Pressable(
        onPress: onPress,
        semanticLabel: name,
        builder: (context, states) {
          final fill = states.contains(WidgetState.pressed) ? colours.muted20 : colours.tint;
          return FocusRing(
            focused: states.contains(WidgetState.focused),
            radius: AioRadius.s8,
            fill: fill,
            child: Container(
              padding: _choicePadding,
              decoration: BoxDecoration(color: fill, borderRadius: BorderRadius.circular(AioRadius.s8)),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                spacing: AioSpace.s6,
                children: [
                  AioAvatar(name: name, diameter: _avatarDiameter, style: AioType.s7SemiBold),
                  Text(name, style: AioType.s12SemiBold.copyWith(color: colours.text)),
                ],
              ),
            ),
          );
        },
      ),
    );
  }
}
