import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';

/// A person's initials in a glass circle. [diameter] lets a row draw its own size.
class AioAvatar extends StatelessWidget {
  const AioAvatar({super.key, required this.name, required this.diameter, required this.style});

  factory AioAvatar.of(AvatarProps props, {Key? key}) {
    final (diameter, style) = switch (props.size) {
      AvatarSize.SMALL => (24.0, AioType.s9SemiBold),
      AvatarSize.MEDIUM => (32.0, AioType.s12SemiBold),
      AvatarSize.LARGE => (40.0, AioType.s14SemiBold),
    };
    return AioAvatar(key: key, name: props.name, diameter: diameter, style: style);
  }

  final String name;
  final double diameter;
  final TextStyle style;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Container(
      width: diameter,
      height: diameter,
      alignment: Alignment.center,
      decoration: BoxDecoration(
        color: colours.surface,
        shape: BoxShape.circle,
        border: Border.all(color: colours.line),
      ),
      child: Text(initials(name), style: style.copyWith(color: colours.muted)),
    );
  }
}

/// The first letters of the first and last word: "Mara Lind" is "ML", "Jonas" is "J".
String initials(String name) {
  final words = name.trim().split(RegExp(r'\s+')).where((word) => word.isNotEmpty).toList();
  if (words.isEmpty) return '';
  final first = words.first.characters.first.toUpperCase();
  if (words.length == 1) return first;
  return first + words.last.characters.first.toUpperCase();
}
