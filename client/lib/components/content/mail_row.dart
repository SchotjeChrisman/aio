import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../basics/avatar.dart';
import '../basics/state_dot.dart';
import '../pressable.dart';

const _avatarDiameter = 36.0;
const _verticalPadding = 11.0;
const _lineGap = 3.0;

/// A mail in a list: sender, time and subject, a dot while unread; it sends `press`.
class AioMailRow extends StatelessWidget {
  const AioMailRow(this.props, {super.key, this.onPress, this.statesController});

  final MailRowProps props;
  final VoidCallback? onPress;
  final WidgetStatesController? statesController;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final selected = props.selected ?? false;
    return Pressable(
      onPress: onPress,
      semanticLabel: '${props.unread ? 'Unread, ' : ''}${props.sender}, ${props.subject}, ${props.time}',
      statesController: statesController,
      builder: (context, states) {
        final tinted = selected || states.contains(WidgetState.pressed);
        return Container(
          padding: const EdgeInsets.symmetric(horizontal: AioSpace.s16, vertical: _verticalPadding),
          decoration: BoxDecoration(
            color: tinted ? colours.tint : null,
            border: Border(bottom: BorderSide(color: colours.line)),
          ),
          child: Row(
            spacing: AioSpace.s12,
            children: [
              AioAvatar(name: props.sender, diameter: _avatarDiameter, style: AioType.s13SemiBold),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  spacing: _lineGap,
                  children: [
                    Row(
                      spacing: AioSpace.s8,
                      children: [
                        if (props.unread) const AioStateDot(Badge.NEW),
                        Expanded(
                          child: Text(
                            props.sender,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: AioType.s14SemiBold.copyWith(color: colours.text),
                          ),
                        ),
                        Text(props.time, style: AioType.s12Regular.copyWith(color: colours.muted)),
                      ],
                    ),
                    Text(
                      props.subject,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: AioType.s13Regular.copyWith(color: colours.muted),
                    ),
                  ],
                ),
              ),
            ],
          ),
        );
      },
    );
  }
}
