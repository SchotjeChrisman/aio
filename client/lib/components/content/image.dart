import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _pictureHeight = 150.0;
const _placeholderIconSize = 24.0;

/// A picture with an optional caption. Until [picture] is given (the client fetches
/// [ImageProps.file] through the runner) it draws an empty frame with an image mark.
class AioImage extends StatelessWidget {
  const AioImage(this.props, {super.key, this.picture});

  final ImageProps props;
  final ImageProvider? picture;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final caption = props.caption;
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AioSpace.s6,
      children: [
        Semantics(
          image: true,
          label: props.description,
          child: Container(
            height: _pictureHeight,
            clipBehavior: Clip.antiAlias,
            decoration: BoxDecoration(
              color: colours.surface,
              borderRadius: BorderRadius.circular(AioRadius.s10),
              border: Border.all(color: colours.line),
            ),
            child: _content(colours),
          ),
        ),
        if (caption != null) Text(caption, style: AioType.s12Regular.copyWith(color: colours.muted)),
      ],
    );
  }

  Widget _content(AioColours colours) {
    final picture = this.picture;
    if (picture == null) {
      return Center(
        child: AioIcon('image', size: _placeholderIconSize, colour: colours.muted),
      );
    }
    return Image(image: picture, fit: BoxFit.cover, excludeFromSemantics: true);
  }
}
