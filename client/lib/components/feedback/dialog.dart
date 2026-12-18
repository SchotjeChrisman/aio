import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

const _sheetPadding = EdgeInsets.fromLTRB(AioSpace.s16, AioSpace.s10, AioSpace.s16, AioSpace.s20);
const _gripWidth = 36.0;
const _gripHeight = 4.0;
const _corner = Radius.circular(AioRadius.s14);
const _centredShadow = BoxShadow(color: Color(0x29000000), offset: Offset(0, 12), blurRadius: 32);

/// A question that needs an answer: a title, a few lines of text and its buttons, which
/// are its children. As a sheet it rises from the bottom edge with a grip; centred it
/// floats in a shadowed card.
class AioDialog extends StatelessWidget {
  const AioDialog(this.props, {super.key, this.children = const []});

  final DialogProps props;

  /// The buttons, in reading order; the last is the main one.
  final List<Widget> children;

  bool get _isSheet => props.form == DialogForm.SHEET;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Semantics(
      scopesRoute: true,
      explicitChildNodes: true,
      child: Container(
        padding: _isSheet ? _sheetPadding : const EdgeInsets.all(AioSpace.s20),
        decoration: BoxDecoration(
          color: colours.field,
          borderRadius: _isSheet ? const BorderRadius.vertical(top: _corner) : const BorderRadius.all(_corner),
          border: _isSheet ? null : Border.all(color: colours.line),
          boxShadow: _isSheet ? null : const [_centredShadow],
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          spacing: AioSpace.s12,
          children: [
            if (_isSheet) _grip(colours),
            Semantics(
              namesRoute: true,
              header: true,
              child: Text(
                props.title,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: AioType.s16Bold.copyWith(color: colours.text),
              ),
            ),
            Text(
              props.text,
              maxLines: 3,
              overflow: TextOverflow.ellipsis,
              style: AioType.s14Regular.copyWith(color: colours.muted),
            ),
            Row(
              mainAxisAlignment: MainAxisAlignment.end,
              crossAxisAlignment: CrossAxisAlignment.start,
              spacing: AioSpace.s8,
              children: children,
            ),
          ],
        ),
      ),
    );
  }

  Widget _grip(AioColours colours) {
    return Center(
      child: Container(
        width: _gripWidth,
        height: _gripHeight,
        decoration: BoxDecoration(color: colours.muted, borderRadius: BorderRadius.circular(AioRadius.s2)),
      ),
    );
  }
}
