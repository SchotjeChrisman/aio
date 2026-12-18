import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _padding = EdgeInsets.fromLTRB(AioSpace.s8, AioSpace.s6, AioSpace.s10, AioSpace.s6);
const _iconSize = 14.0;

/// A file attached to a mail, by name and size; pressing it sends `open`.
class AioAttachment extends StatelessWidget {
  const AioAttachment(this.props, {super.key, this.onOpen, this.statesController});

  final AttachmentProps props;
  final VoidCallback? onOpen;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final description = '${props.name}  ·  ${props.size}';
    return Pressable(
      onPress: onOpen,
      semanticLabel: description,
      statesController: statesController,
      builder: (context, states) {
        final focused = states.contains(WidgetState.focused);
        final fill = states.contains(WidgetState.pressed) ? colours.tint : null;
        return FocusRing(
          focused: focused,
          radius: AioRadius.s8,
          fill: fill,
          child: Container(
            padding: _padding,
            decoration: BoxDecoration(
              color: fill,
              borderRadius: BorderRadius.circular(AioRadius.s8),
              border: focused ? null : Border.all(color: colours.line),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              spacing: AioSpace.s6,
              children: [
                AioIcon('attachment', size: _iconSize, colour: colours.muted),
                Flexible(
                  child: Text(
                    description,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: AioType.s12SemiBold.copyWith(color: colours.text),
                  ),
                ),
              ],
            ),
          ),
        );
      },
    );
  }
}
