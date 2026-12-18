import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';

const _iconSize = 14.0;
const _quoteEdgeWidth = 2.0;
const _quoteMaxLines = 3;

/// The text a mail quotes, collapsed behind [QuotedTextProps.showLabel] until opened.
class AioQuotedText extends StatefulWidget {
  const AioQuotedText(this.props, {super.key, this.initiallyOpen = false, this.statesController});

  final QuotedTextProps props;
  final bool initiallyOpen;
  final WidgetStatesController? statesController;

  @override
  State<AioQuotedText> createState() => _AioQuotedTextState();
}

class _AioQuotedTextState extends State<AioQuotedText> {
  late bool _open = widget.initiallyOpen;

  void _toggle() => setState(() => _open = !_open);

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final toggle = Semantics(
      expanded: _open,
      child: Pressable(
        onPress: _toggle,
        semanticLabel: _open ? widget.props.hideLabel : widget.props.showLabel,
        statesController: widget.statesController,
        builder: (context, states) => FocusRing(
          focused: states.contains(WidgetState.focused),
          radius: AioRadius.s4,
          child: Row(
            mainAxisSize: MainAxisSize.min,
            spacing: AioSpace.s6,
            children: [
              AioIcon(_open ? 'expand' : 'open', size: _iconSize, colour: colours.muted),
              Text(
                _open ? widget.props.hideLabel : widget.props.showLabel,
                style: AioType.s12SemiBold.copyWith(color: colours.muted),
              ),
            ],
          ),
        ),
      ),
    );
    if (!_open) return Align(alignment: Alignment.centerLeft, child: toggle);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AioSpace.s8,
      children: [
        toggle,
        Container(
          width: double.infinity,
          padding: const EdgeInsets.only(left: AioSpace.s12),
          decoration: BoxDecoration(
            border: Border(
              left: BorderSide(color: colours.muted, width: _quoteEdgeWidth),
            ),
          ),
          child: Text(
            widget.props.text,
            maxLines: _quoteMaxLines,
            overflow: TextOverflow.ellipsis,
            style: AioType.s13Regular.copyWith(color: colours.muted),
          ),
        ),
      ],
    );
  }
}
