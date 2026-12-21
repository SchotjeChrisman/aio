import 'package:flutter/widgets.dart';

import '../design/theme.dart';
import '../design/tokens.g.dart';
import 'pairing_text.dart';

/// A whole certificate fingerprint under its label, in groups of four that wrap, for the
/// user to compare with another screen.
class FingerprintText extends StatelessWidget {
  const FingerprintText({super.key, required this.label, required this.fingerprint});

  final String label;
  final String fingerprint;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AioSpace.s4,
      children: [
        Text(label, style: AioType.s12SemiBold.copyWith(color: colours.muted)),
        Text(groupedFingerprint(fingerprint), style: AioType.s14Regular.copyWith(color: colours.text)),
      ],
    );
  }
}
