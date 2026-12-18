import 'package:flutter/widgets.dart';

import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../actions/icon_button.dart';

/// Copy the answer and ask again, sending `copy` and `retry`. Its props are empty, so it takes none.
class AioAnswerActions extends StatelessWidget {
  const AioAnswerActions({super.key, this.onCopy, this.onRetry});

  final VoidCallback? onCopy;
  final VoidCallback? onRetry;

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      spacing: AioSpace.s2,
      children: [
        AioIconButton(
          IconButtonProps(icon: 'copy', label: 'Copy', kind: IconButtonKind.PLAIN),
          onPress: onCopy,
        ),
        AioIconButton(
          IconButtonProps(icon: 'retry', label: 'Ask again', kind: IconButtonKind.PLAIN),
          onPress: onRetry,
        ),
      ],
    );
  }
}
