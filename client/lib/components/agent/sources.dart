import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../glyphs/glyph.dart';
import '../../protocol/catalog.g.dart';
import '../focus_ring.dart';
import '../pressable.dart';
import 'fold_toggle.dart';

const _rowPadding = EdgeInsets.symmetric(horizontal: AioSpace.s8, vertical: AioSpace.s6);
const _numberSize = 18.0;
const _tileSize = 20.0;
const _glyphSize = 11.0;
const _openIconSize = 14.0;

/// The answer's sources, numbered as it cites them and folded under [SourcesProps.label];
/// pressing one sends `open` with it, to show its screen.
class AioSources extends StatefulWidget {
  const AioSources(this.props, {super.key, this.onOpen, this.initiallyOpen = false, this.statesController});

  final SourcesProps props;
  final ValueChanged<Source>? onOpen;
  final bool initiallyOpen;
  final WidgetStatesController? statesController;

  @override
  State<AioSources> createState() => _AioSourcesState();
}

class _AioSourcesState extends State<AioSources> {
  late bool _isOpen = widget.initiallyOpen;

  void _toggle() => setState(() => _isOpen = !_isOpen);

  @override
  Widget build(BuildContext context) {
    final onOpen = widget.onOpen;
    final sources = widget.props.sources;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AioSpace.s6,
      children: [
        FoldToggle(
          icon: 'sources',
          label: widget.props.label,
          labelStyle: AioType.s12SemiBold,
          isOpen: _isOpen,
          onPress: _toggle,
          statesController: widget.statesController,
        ),
        if (_isOpen)
          for (final (index, source) in sources.indexed)
            _SourceRow(number: index + 1, source: source, onPress: onOpen == null ? null : () => onOpen(source)),
      ],
    );
  }
}

class _SourceRow extends StatelessWidget {
  const _SourceRow({required this.number, required this.source, this.onPress});

  final int number;
  final Source source;
  final VoidCallback? onPress;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Pressable(
      onPress: onPress,
      semanticLabel: '$number, ${source.app}, ${source.title}',
      builder: (context, states) {
        final fill = states.contains(WidgetState.pressed) ? colours.tint : colours.surface;
        return FocusRing(
          focused: states.contains(WidgetState.focused),
          radius: AioRadius.s8,
          fill: fill,
          child: Container(
            padding: _rowPadding,
            decoration: BoxDecoration(color: fill, borderRadius: BorderRadius.circular(AioRadius.s8)),
            child: Row(
              spacing: AioSpace.s8,
              children: [
                Container(
                  width: _numberSize,
                  height: _numberSize,
                  alignment: Alignment.center,
                  decoration: BoxDecoration(
                    borderRadius: BorderRadius.circular(AioRadius.s4),
                    border: Border.all(color: colours.line),
                  ),
                  child: Text('$number', style: AioType.s10Bold.copyWith(color: colours.muted)),
                ),
                Container(
                  width: _tileSize,
                  height: _tileSize,
                  alignment: Alignment.center,
                  decoration: BoxDecoration(color: colours.surface, borderRadius: BorderRadius.circular(AioRadius.s4)),
                  child: AppGlyph(source.app, size: _glyphSize, ink: colours.text),
                ),
                Expanded(
                  child: Text(
                    source.title,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: AioType.s12Regular.copyWith(color: colours.text),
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
