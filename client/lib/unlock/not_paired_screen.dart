import 'package:flutter/widgets.dart';

import '../components/actions/text_action.dart';
import '../components/content/card.dart';
import '../components/content/details.dart';
import '../components/feedback/progress.dart';
import '../design/theme.dart';
import '../design/tokens.g.dart';
import '../protocol/catalog.g.dart';
import '../shell/link_screens.dart';
import 'pairing_text.dart';

/// The unlock service does not take this device's certificate: it paired and waits for a
/// paired device's confirm, or it was removed. Shows the first characters of its fingerprint,
/// which the confirming device shows too (SPEC 3).
class NotPairedScreen extends StatelessWidget {
  const NotPairedScreen({
    super.key,
    required this.deviceName,
    required this.deviceFingerprint,
    required this.server,
    required this.onPairAgain,
  });

  final String deviceName;
  final String deviceFingerprint;
  final String server;
  final VoidCallback onPairAgain;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final textStyle = AioType.s14RegularParagraph.copyWith(color: colours.text);
    return CentredColumn(
      children: [
        AioCard(
          CardProps(title: 'Confirm this device on a paired device'),
          children: [
            Text(
              'The paired device that made the code now asks "Add $deviceName?". Confirm there if it shows the same code.',
              style: textStyle,
            ),
            AioDetails(
              DetailsProps(
                rows: [
                  LabelledValue(label: 'Device', value: deviceName),
                  LabelledValue(label: 'Code', value: shortFingerprint(deviceFingerprint)),
                ],
              ),
            ),
            Padding(
              padding: const EdgeInsets.only(bottom: AioSpace.s6),
              child: Text(
                'If this device was removed from AIO, pair it again with a new code.',
                style: AioType.s12Regular.copyWith(color: colours.muted),
              ),
            ),
          ],
        ),
        AioProgress(ProgressProps(label: 'Waiting for AIO at $server to let this device in')),
        Align(
          alignment: Alignment.centerLeft,
          child: AioTextAction(
            TextActionProps(label: 'Pair again', tone: TextActionTone.ACCENT),
            onPress: onPairAgain,
          ),
        ),
      ],
    );
  }
}
