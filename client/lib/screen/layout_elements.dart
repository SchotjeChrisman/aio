/// The layout elements of catalog 1, which have no component of their own: Screen,
/// Column, Row, List, Embed and Text.
library;

import 'package:flutter/widgets.dart';

import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../protocol/catalog.g.dart';
import 'element_context.dart';

const _headerType = 'Header';

/// The page: a Header that leads it stays at the top while the rest scrolls beneath it.
/// Embedded, it takes only the height its children need.
Widget buildScreen(ElementContext element) {
  final (headers, rest) = _leadingHeader(element);
  final body = Column(crossAxisAlignment: CrossAxisAlignment.stretch, mainAxisSize: MainAxisSize.min, children: rest);
  if (element.isEmbedded) return Column(mainAxisSize: MainAxisSize.min, children: [...headers, body]);
  return Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: [
      ...headers,
      Expanded(child: SingleChildScrollView(child: body)),
    ],
  );
}

(List<Widget>, List<Widget>) _leadingHeader(ElementContext element) {
  final ids = element.childIds;
  final leadsWithHeader = ids.isNotEmpty && element.elementType(ids.first) == _headerType;
  final widgets = [for (final id in ids) ?element.buildChild(id, element.bindings)];
  if (!leadsWithHeader || widgets.isEmpty) return (const [], widgets);
  return (widgets.take(1).toList(), widgets.skip(1).toList());
}

Widget buildColumn(ElementContext element) {
  final props = ColumnProps.fromJson(element.props);
  return Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    mainAxisSize: MainAxisSize.min,
    spacing: (props.gap ?? 0).toDouble(),
    children: element.children(),
  );
}

Widget buildRow(ElementContext element) {
  final props = RowProps.fromJson(element.props);
  return Row(
    spacing: (props.gap ?? 0).toDouble(),
    children: [for (final child in element.children()) Flexible(child: child)],
  );
}

/// The template once per item, each with `$item` pointing into its item.
Widget buildList(ElementContext element) {
  final props = ListProps.fromJson(element.props);
  return Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    mainAxisSize: MainAxisSize.min,
    children: [
      for (final (index, item) in props.items.indexed)
        if (element.buildChild(props.template, element.bindings.withItem(item)) case final row?)
          KeyedSubtree(key: ValueKey('${props.template}#$index'), child: row),
    ],
  );
}

Widget buildEmbed(ElementContext element) => element.embedScreen(EmbedProps.fromJson(element.props).screen);

Widget buildText(ElementContext element) => _ScreenText(TextProps.fromJson(element.props));

class _ScreenText extends StatelessWidget {
  const _ScreenText(this.props);

  final TextProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final isMuted = props.muted ?? false;
    return Text(props.text, style: AioType.s14Regular.copyWith(color: isMuted ? colours.muted : colours.text));
  }
}
