import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';
import 'calendar_names.dart';
import 'field_box.dart';

const _iconSize = 16.0;

/// A date ("Fri 18 December") or a time ("20:00"), written out from its ISO value;
/// pressing it sends `press`, for the screen to offer a picker.
class AioDateAndTimeField extends StatelessWidget {
  const AioDateAndTimeField(this.props, {super.key, this.onPress});

  final DateTimeFieldProps props;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final (icon, text) = switch (props.kind) {
      DateTimeKind.DATE => ('calendar', writtenDate(DateTime.parse(props.value))),
      DateTimeKind.TIME => ('time', props.value),
    };
    return Pressable(
      onPress: onPress,
      builder: (context, states) => FocusRing(
        focused: states.contains(WidgetState.focused),
        radius: AioRadius.s8,
        child: FieldBox(
          padding: const EdgeInsets.symmetric(horizontal: AioSpace.s12, vertical: AioSpace.s10),
          child: Row(
            spacing: AioSpace.s8,
            children: [
              AioIcon(icon, size: _iconSize, colour: colours.muted),
              Expanded(
                child: Text(
                  text,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: AioType.s14Regular.copyWith(color: colours.text),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// "Fri 18 December".
String writtenDate(DateTime date) => '${weekdayShortNames[date.weekday - 1]} ${date.day} ${monthNames[date.month - 1]}';
