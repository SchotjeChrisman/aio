import 'package:flutter/widgets.dart';
import 'package:lucide_icons_flutter/lucide_icons.dart';

/// The Lucide interface icons AIO uses, by the name a screen gives them (the names of the
/// design file's interface icons, in kebab case).
const interfaceIcons = <String, IconData>{
  'home': LucideIcons.house,
  'add': LucideIcons.plus,
  'all-apps': LucideIcons.layoutGrid,
  'back': LucideIcons.arrowLeft,
  'forward-in-history': LucideIcons.arrowRight,
  'crumb-separator': LucideIcons.chevronRight,
  'reply': LucideIcons.reply,
  'forward': LucideIcons.forward,
  'close': LucideIcons.x,
  'search': LucideIcons.search,
  'reply-all': LucideIcons.replyAll,
  'attachment': LucideIcons.paperclip,
  'archive': LucideIcons.archive,
  'delete': LucideIcons.trash2,
  'done': LucideIcons.check,
  'expand': LucideIcons.chevronDown,
  'open': LucideIcons.chevronRight,
  'calendar': LucideIcons.calendar,
  'time': LucideIcons.clock,
  'more': LucideIcons.ellipsis,
  'send': LucideIcons.send,
  'info': LucideIcons.info,
  'warning': LucideIcons.triangleAlert,
  'error': LucideIcons.circleAlert,
  'working': LucideIcons.loaderCircle,
  'open-outside': LucideIcons.externalLink,
  'remove': LucideIcons.minus,
  'success': LucideIcons.circleCheck,
  'offline': LucideIcons.cloudOff,
  'retry': LucideIcons.refreshCw,
  'edit': LucideIcons.pencil,
  'file': LucideIcons.fileText,
  'image': LucideIcons.image,
  'place': LucideIcons.mapPin,
  'person': LucideIcons.user,
  'link': LucideIcons.link,
  'waiting': LucideIcons.hourglass,
  'locked': LucideIcons.lock,
  'play': LucideIcons.play,
  'voice': LucideIcons.mic,
  'settings': LucideIcons.settings,
  'notify': LucideIcons.bell,
  'failed': LucideIcons.circleX,
  'copy': LucideIcons.copy,
  'new-conversation': LucideIcons.messageSquarePlus,
  'stop': LucideIcons.square,
  'sources': LucideIcons.bookOpen,
  'mark-read': LucideIcons.mailOpen,
  'mark-unread': LucideIcons.mail,
};

/// A named interface icon; a name AIO does not know draws nothing in its place.
class AioIcon extends StatelessWidget {
  const AioIcon(this.name, {super.key, required this.size, required this.colour});

  final String name;
  final double size;
  final Color colour;

  @override
  Widget build(BuildContext context) {
    final icon = interfaceIcons[name];
    if (icon == null) return SizedBox.square(dimension: size);
    return Icon(icon, size: size, color: colour);
  }
}
