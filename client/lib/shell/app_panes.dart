import 'package:flutter/widgets.dart';

import '../components/shell/header.dart';
import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../protocol/catalog.g.dart';
import '../screen/layout_elements.dart';
import '../screen/screen_view.dart';
import '../session/client_session.dart';

/// The approved desktop screens' mail list width.
const listPaneWidth = 300.0;

/// The thread column's width beside the agent panel in the approved Opened mail screen; wider
/// lines are hard to read.
const _readingColumnMaxWidth = 544.0;
const _readingPanePadding = EdgeInsets.fromLTRB(AioSpace.s24, AioSpace.s14, AioSpace.s24, AioSpace.s20);
const _nothingSelected = 'Nothing selected';

/// An app on a wide window: its start screen as the list pane, the deepest screen of its
/// stack as the reading pane beside it, and one header above both for the screen read.
class AppPanes extends StatelessWidget {
  const AppPanes({super.key, required this.session, required this.stack});

  final ClientSession session;

  /// The open app's screens, its start screen first.
  final List<String> stack;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final start = stack.first;
    final selected = stack.length > 1 ? stack.last : null;
    final edge = BorderSide(color: colours.line);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        _PaneHeader(session: session, screen: selected ?? start),
        Expanded(
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Container(
                width: listPaneWidth,
                decoration: BoxDecoration(
                  color: colours.raised,
                  border: Border(top: edge, right: edge),
                ),
                child: ScreenView(key: ValueKey(start), session: session, screen: start, hasShellHeader: true),
              ),
              Expanded(
                child: Padding(
                  padding: _readingPanePadding,
                  child: selected == null
                      ? Center(
                          child: Text(_nothingSelected, style: AioType.s14Regular.copyWith(color: colours.muted)),
                        )
                      : Align(
                          alignment: Alignment.topLeft,
                          child: ConstrainedBox(
                            constraints: const BoxConstraints(maxWidth: _readingColumnMaxWidth),
                            child: ScreenView(
                              key: ValueKey(selected),
                              session: session,
                              screen: selected,
                              hasShellHeader: true,
                            ),
                          ),
                        ),
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

/// The Header [screen] leads with, drawn in its desktop place whatever place the app sent;
/// the app's name until the screen has arrived.
class _PaneHeader extends StatelessWidget {
  const _PaneHeader({required this.session, required this.screen});

  final ClientSession session;
  final String screen;

  @override
  Widget build(BuildContext context) {
    final model = session.screen(screen);
    final sent = model == null ? null : leadingHeaderProps(model);
    final trailLength = sent?.trail?.length ?? 0;
    return AioHeader(
      HeaderProps(
        place: HeaderPlace.DESKTOP,
        trail: sent?.trail,
        title: sent?.title ?? session.openApp?.title ?? '',
        note: sent?.note,
      ),
      onOpen: (index) => session.openTrailPlace(index, trailLength),
    );
  }
}
