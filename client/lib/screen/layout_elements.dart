/// The layout elements of catalog 1, which have no component of their own: Screen,
/// Column, Row, List, Embed and Text.
library;

import 'package:flutter/widgets.dart';

import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../protocol/catalog.g.dart';
import '../session/screen_model.dart';
import 'bindings.dart';
import 'element_context.dart';

const _headerType = 'Header';
const _textType = 'Text';

/// The page: a Header that leads it stays at the top while the rest scrolls beneath it,
/// unless the shell draws that Header itself. Embedded, it takes only the height its
/// children need.
Widget buildScreen(ElementContext element) {
  var (headers, rest) = _leadingHeader(element);
  if (element.hasShellHeader) headers = const [];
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

/// The props of the Header that leads [model]'s screen, read from the state shown now; null
/// while the screen has none or it does not match the catalog.
HeaderProps? leadingHeaderProps(ScreenModel model) {
  final children = model.elements[model.root]?['children'];
  if (children is! List || children.isEmpty) return null;
  final header = model.elements[children.first];
  if (header is! Map<String, dynamic> || header['type'] != _headerType) return null;
  try {
    return HeaderProps.fromJson(resolveBound(header['props'] ?? const {}, Bindings(state: model.state)) as Map<String, dynamic>);
  } on TypeError {
    debugPrint('screen ${model.screen}: its Header does not match catalog 1');
    return null;
  }
}

/// A title Text takes the row's free space and the rest keep their own width at the row's
/// end (a thread's subject with its count and tools). Without one, every child may shrink.
Widget buildRow(ElementContext element) {
  final props = RowProps.fromJson(element.props);
  final titles = {for (final id in element.childIds) if (_isTitleText(element.elementNamed(id))) id};
  return Row(
    spacing: (props.gap ?? 0).toDouble(),
    children: [
      for (final id in element.childIds)
        if (element.buildChild(id, element.bindings) case final child?)
          titles.contains(id) ? Expanded(child: child) : (titles.isEmpty ? Flexible(child: child) : child),
    ],
  );
}

bool _isTitleText(Map<String, dynamic>? element) =>
    element?['type'] == _textType && textSizeValues.map[(element?['props'] as Map?)?['size']] == TextSize.TITLE;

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

/// The type tokens of Text's sizes, as the approved screens set a thread's head.
const textSizeStyles = {TextSize.TITLE: AioType.s16Bold, TextSize.BODY: AioType.s14Regular, TextSize.NOTE: AioType.s12Regular};

class _ScreenText extends StatelessWidget {
  const _ScreenText(this.props);

  final TextProps props;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final isMuted = props.muted ?? false;
    final size = props.size ?? TextSize.BODY;
    final text = Text(props.text, style: textSizeStyles[size]!.copyWith(color: isMuted ? colours.muted : colours.text));
    return size == TextSize.TITLE ? Semantics(header: true, child: text) : text;
  }
}
