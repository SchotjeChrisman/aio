import 'package:flutter/widgets.dart';

import '../design/theme.dart';
import '../design/tokens.g.dart';

/// One component set as the gallery and the golden tests show it: every variant, in the
/// light theme above the dark one, as on the Components page.
class Specimen {
  const Specimen(this.name, this.variants, {this.variantWidth});

  final String name;
  final List<Variant> variants;

  /// A fixed width for components that fill their row (a phone's width less its margins).
  final double? variantWidth;
}

class Variant {
  const Variant(this.label, this.build);

  final String label;
  final WidgetBuilder build;
}

/// The width a full-width component gets on a phone: its width less the side margins.
const phoneRowWidth = 328.0;

class SpecimenSheet extends StatelessWidget {
  const SpecimenSheet(this.specimen, {super.key});

  final Specimen specimen;

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        for (final colours in const [AioColours.light, AioColours.dark])
          AioTheme(
            colours: colours,
            child: AioPage(child: _Variants(specimen)),
          ),
      ],
    );
  }
}

class _Variants extends StatelessWidget {
  const _Variants(this.specimen);

  final Specimen specimen;

  @override
  Widget build(BuildContext context) {
    final width = specimen.variantWidth;
    return Padding(
      padding: const EdgeInsets.all(AioSpace.s24),
      child: Wrap(
        spacing: AioSpace.s20,
        runSpacing: AioSpace.s20,
        crossAxisAlignment: WrapCrossAlignment.start,
        children: [
          for (final variant in specimen.variants)
            Semantics(
              container: true,
              label: variant.label,
              child: SizedBox(
                width: width,
                child: Builder(builder: variant.build),
              ),
            ),
        ],
      ),
    );
  }
}
