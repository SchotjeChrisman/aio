import '../../components/shell/breadcrumbs.dart';
import '../../components/shell/drawer_edge.dart';
import '../../components/shell/drawer_row.dart';
import '../../components/shell/greeting.dart';
import '../../components/shell/header.dart';
import '../../components/shell/section_heading.dart';
import '../../components/shell/sidebar_row.dart';
import '../../components/shell/tabs.dart';
import '../../protocol/catalog.g.dart';
import '../specimen.dart';

/// The width of a phone screen, for the parts that run edge to edge.
const _screenWidth = 360.0;
const _breadcrumbsWidth = 280.0;
const _sidebarRowWidth = 188.0;

const _mailTabs = ['Inbox', 'Sent', 'Drafts', 'Archive'];

final shellSpecimens = [
  Specimen('Header', [
    Variant('Home', (_) => AioHeader(HeaderProps(place: HeaderPlace.HOME, title: 'Home'))),
    Variant(
      'App',
      (_) => AioHeader(HeaderProps(place: HeaderPlace.APP, trail: ['Mail'], title: 'Inbox', note: '3 unread')),
    ),
    Variant(
      'Deep',
      (_) => AioHeader(HeaderProps(place: HeaderPlace.DEEP, trail: ['Mail', 'Inbox'], title: 'Dinner on Friday?')),
    ),
    Variant(
      'Desktop',
      (_) => AioHeader(HeaderProps(place: HeaderPlace.DESKTOP, trail: ['Mail', 'Inbox'], title: 'Dinner on Friday?')),
    ),
  ], variantWidth: _screenWidth),
  Specimen('Breadcrumbs', [
    Variant('1', (_) => AioBreadcrumbs(BreadcrumbsProps(trail: ['Mail']))),
    Variant('2', (_) => AioBreadcrumbs(BreadcrumbsProps(trail: ['Mail', 'Inbox']))),
    Variant('3', (_) => AioBreadcrumbs(BreadcrumbsProps(trail: ['Mail', 'Inbox', 'Dinner on Friday?']))),
  ], variantWidth: _breadcrumbsWidth),
  Specimen('Sidebar row', [
    Variant('Default', (_) => AioSidebarRow(SidebarRowProps(app: 'Notes', label: 'Notes'))),
    Variant('Open', (_) => AioSidebarRow(SidebarRowProps(app: 'Mail', label: 'Mail', open: true, badge: Badge.NEW))),
    Variant('Home', (_) => AioSidebarRow(SidebarRowProps(label: 'Home'))),
  ], variantWidth: _sidebarRowWidth),
  Specimen('Drawer row', [
    Variant('Default', (_) => AioDrawerRow(DrawerRowProps(app: 'Notes', label: 'Notes'))),
    Variant('New', (_) => AioDrawerRow(DrawerRowProps(app: 'Mail', label: 'Mail', badge: Badge.NEW))),
  ], variantWidth: phoneRowWidth),
  Specimen('Drawer edge', [Variant('Default', (_) => const AioDrawerEdge())], variantWidth: _screenWidth),
  Specimen('Section heading', [
    Variant('None', (_) => AioSectionHeading(SectionHeadingProps(text: 'Suggested'))),
    Variant('Edit', (_) => AioSectionHeading(SectionHeadingProps(text: 'Widgets', action: 'Edit'))),
  ], variantWidth: phoneRowWidth),
  Specimen('Greeting', [
    Variant('Default', (_) => AioGreeting(GreetingProps(greeting: 'Good morning', date: 'Monday 14 December'))),
  ], variantWidth: phoneRowWidth),
  Specimen('Tabs', [
    for (final chosen in ['Inbox', 'Sent']) Variant(chosen, (_) => AioTabs(TabsProps(tabs: _mailTabs, value: chosen))),
  ], variantWidth: phoneRowWidth),
];
