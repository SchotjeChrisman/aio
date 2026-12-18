import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';
import 'field_box.dart';
import 'field_text.dart';

const _verticalPadding = 9.0;
const _searchIconSize = 16.0;
const _clearIconSize = 14.0;

/// Typed, it offers a cross that clears it, sending `change` with nothing.
class AioSearchField extends StatelessWidget {
  const AioSearchField(this.props, {super.key, this.onChange, this.onSubmit});

  final SearchFieldProps props;
  final ValueChanged<String>? onChange;
  final VoidCallback? onSubmit;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final onChange = this.onChange;
    return FieldBox(
      padding: const EdgeInsets.symmetric(horizontal: AioSpace.s12, vertical: _verticalPadding),
      child: Row(
        spacing: AioSpace.s8,
        children: [
          AioIcon('search', size: _searchIconSize, colour: colours.muted),
          Expanded(
            child: FieldText(
              value: props.value,
              placeholder: props.placeholder,
              style: AioType.s14Regular.copyWith(color: colours.text),
              onChange: onChange,
              onSubmit: onSubmit,
            ),
          ),
          if (props.value.isNotEmpty)
            Pressable(
              onPress: onChange == null ? null : () => onChange(''),
              semanticLabel: 'Clear',
              builder: (context, states) => FocusRing(
                focused: states.contains(WidgetState.focused),
                radius: AioRadius.s4,
                child: AioIcon('close', size: _clearIconSize, colour: colours.muted),
              ),
            ),
        ],
      ),
    );
  }
}
