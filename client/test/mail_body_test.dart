import 'package:aio_client/components/content/mail.dart';
import 'package:aio_client/design/theme.dart';
import 'package:aio_client/design/tokens.g.dart';
import 'package:aio_client/protocol/catalog.g.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  testWidgets('paragraphs of a mail sit half a line apart, not a blank line', (tester) async {
    await tester.pumpWidget(
      Directionality(
        textDirection: TextDirection.ltr,
        child: AioTheme(
          colours: AioColours.light,
          child: AioMail(
            MailProps(
              sender: 'Orla Venn',
              address: '',
              recipients: 'to you',
              time: '1 Dec',
              body: '<p>Hi,</p><p>Orla</p>',
            ),
          ),
        ),
      ),
    );
    final gap = tester.getTopLeft(find.text('Orla')).dy - tester.getBottomLeft(find.text('Hi,')).dy;
    expect(gap, AioSpace.s10);
  });
}
