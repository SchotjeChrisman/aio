import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _iconSize = 16.0;
const _padding = EdgeInsets.symmetric(horizontal: AioSpace.s12, vertical: AioSpace.s10);

/// A boxed message above content: an icon by tone, a title and up to two lines of text.
class AioNotice extends StatelessWidget {
  const AioNotice(this.props, {super.key});

  final NoticeProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final (icon, ink) = switch (props.tone) {
      NoticeTone.INFO => ('info', colours.text),
      NoticeTone.OFFLINE => ('offline', colours.text),
      NoticeTone.WARNING => ('warning', colours.due),
      NoticeTone.ERROR => ('error', colours.text),
    };
    return Semantics(
      container: true,
      liveRegion: true,
      child: Container(
        padding: _padding,
        decoration: BoxDecoration(
          color: colours.surface,
          borderRadius: BorderRadius.circular(AioRadius.s10),
          border: Border.all(color: colours.line),
        ),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          spacing: AioSpace.s10,
          children: [
            AioIcon(icon, size: _iconSize, colour: ink),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                spacing: AioSpace.s2,
                children: [
                  Text(
                    props.title,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: AioType.s13Bold.copyWith(color: colours.text),
                  ),
                  Text(
                    props.text,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: AioType.s12Regular.copyWith(color: colours.muted),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
