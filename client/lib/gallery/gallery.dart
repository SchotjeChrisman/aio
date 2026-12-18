import 'package:flutter/widgets.dart';

import '../design/tokens.g.dart';
import 'specimen.dart';
import 'specimens.dart';

const _galleryBackground = Color(0xFF111113);
const _galleryInk = Color(0xFFF2F2F3);

/// Every component, light above dark, for the user to review on phone and desktop.
class GalleryApp extends StatelessWidget {
  const GalleryApp({super.key});

  @override
  Widget build(BuildContext context) {
    return WidgetsApp(
      title: 'AIO components',
      color: _galleryBackground,
      debugShowCheckedModeBanner: false,
      builder: (context, _) => ColoredBox(
        color: _galleryBackground,
        child: SafeArea(
          child: ListView.builder(
            itemCount: allSpecimens.length,
            itemBuilder: (context, index) => _SpecimenSection(allSpecimens[index]),
          ),
        ),
      ),
    );
  }
}

class _SpecimenSection extends StatelessWidget {
  const _SpecimenSection(this.specimen);

  final Specimen specimen;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(bottom: AioSpace.s28),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.all(AioSpace.s16),
            child: Text(specimen.name, style: AioType.s16Bold.copyWith(color: _galleryInk)),
          ),
          SpecimenSheet(specimen),
        ],
      ),
    );
  }
}
