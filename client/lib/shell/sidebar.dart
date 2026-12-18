import 'package:flutter/widgets.dart';

import '../components/shell/sidebar_row.dart';
import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../protocol/catalog.g.dart';
import '../protocol/link.g.dart' as link;
import '../session/client_session.dart';

/// The approved desktop screens' sidebar width.
const sidebarWidth = 208.0;
const _padding = EdgeInsets.fromLTRB(AioSpace.s10, AioSpace.s14, AioSpace.s10, AioSpace.s14);
const _rowGap = AioSpace.s2;

/// The Home row, then one row per app the runner lists, alphabetically; the open one marked.
class Sidebar extends StatelessWidget {
  const Sidebar({super.key, required this.session});

  final ClientSession session;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final openApp = session.navigation.openApp;
    final apps = [...session.apps]..sort((a, b) => a.title.toLowerCase().compareTo(b.title.toLowerCase()));
    return Container(
      width: sidebarWidth,
      padding: _padding,
      decoration: BoxDecoration(border: Border(right: BorderSide(color: colours.line))),
      child: SingleChildScrollView(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          spacing: _rowGap,
          children: [
            AioSidebarRow(SidebarRowProps(label: 'Home', open: openApp == null), onPress: session.showHome),
            for (final app in apps)
              AioSidebarRow(
                SidebarRowProps(app: app.glyph, label: app.title, open: app.name == openApp, badge: _badge(app.badge)),
                onPress: () => session.showApp(app),
              ),
          ],
        ),
      ),
    );
  }
}

/// link.g.dart and catalog.g.dart each generate the protocol's one Badge enum.
Badge? _badge(link.Badge? badge) => badge == null ? null : Badge.values.byName(badge.name);
