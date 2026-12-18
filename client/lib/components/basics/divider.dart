import 'package:flutter/widgets.dart';

import '../../design/theme.dart';

const _thickness = 1.0;

/// A hairline across the full width of its parent.
class AioDivider extends StatelessWidget {
  const AioDivider({super.key});

  @override
  Widget build(BuildContext context) {
    return Container(height: _thickness, color: AioTheme.of(context).line);
  }
}
