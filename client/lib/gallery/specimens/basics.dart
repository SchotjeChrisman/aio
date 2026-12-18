import '../../components/basics/app_icon.dart';
import '../../components/basics/avatar.dart';
import '../../components/basics/divider.dart';
import '../../components/basics/state_dot.dart';
import '../../protocol/catalog.g.dart';
import '../specimen.dart';

const _dividerWidth = 200.0;

final basicsSpecimens = [
  Specimen('App icon', [
    for (final size in [AppIconSize.SMALL, AppIconSize.LARGE])
      for (final badge in [null, Badge.NEW, Badge.DUE])
        Variant(
          '${badge?.name ?? 'None'}, ${size.name}',
          (_) => AioAppIcon(AppIconProps(app: 'Notes', badge: badge, size: size)),
        ),
  ]),
  Specimen('State dot', [
    for (final state in [Badge.NEW, Badge.DUE]) Variant(state.name, (_) => AioStateDot(state)),
  ]),
  Specimen('Avatar', [
    for (final size in [AvatarSize.SMALL, AvatarSize.MEDIUM, AvatarSize.LARGE])
      Variant(size.name, (_) => AioAvatar.of(AvatarProps(name: 'Mara Lind', size: size))),
  ]),
  Specimen('Divider', [Variant('Default', (_) => const AioDivider())], variantWidth: _dividerWidth),
];
