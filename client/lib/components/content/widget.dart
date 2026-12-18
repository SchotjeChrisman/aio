import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../glyphs/glyph.dart';
import '../../protocol/catalog.g.dart';

const _height = 124.0;
const _glyphSize = 16.0;
const _detailMaxLines = 2;

/// A Home widget's face, as tall as Home's widget slot: the app above a big value with its
/// unit and a line under it.
class AioWidget extends StatelessWidget {
  const AioWidget(this.props, {super.key});

  final WidgetProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final detail = props.detail;
    return Container(
      height: _height,
      // No bottom padding: a two-line detail runs into it, as the design's fixed face does.
      padding: const EdgeInsets.fromLTRB(AioSpace.s12, AioSpace.s12, AioSpace.s12, 0),
      decoration: BoxDecoration(
        color: colours.surface,
        borderRadius: BorderRadius.circular(AioRadius.s10),
        border: Border.all(color: colours.line),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AioSpace.s8,
        children: [
          Row(
            mainAxisSize: MainAxisSize.min,
            spacing: AioSpace.s6,
            children: [
              AppGlyph(props.app, size: _glyphSize, ink: colours.muted),
              Text(props.title, style: AioType.s12Bold.copyWith(color: colours.muted)),
            ],
          ),
          Row(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.baseline,
            textBaseline: TextBaseline.alphabetic,
            spacing: AioSpace.s6,
            children: [
              Text(props.value, style: AioType.s28Bold.copyWith(color: colours.text)),
              Text(props.unit, style: AioType.s12Regular.copyWith(color: colours.muted)),
            ],
          ),
          if (detail != null)
            Flexible(
              child: Text(
                detail,
                maxLines: _detailMaxLines,
                overflow: TextOverflow.ellipsis,
                style: AioType.s12Regular.copyWith(color: colours.muted),
              ),
            ),
        ],
      ),
    );
  }
}
