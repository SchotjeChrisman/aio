import 'package:aio_client/gallery/specimens.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('every set of the Components page has exactly one specimen', () {
    final names = allSpecimens.map((specimen) => specimen.name).toList();
    expect(names.toSet().length, names.length, reason: 'a set has two specimens');
    expect(componentOrder.where((name) => !names.contains(name)), isEmpty, reason: 'sets without a specimen');
    expect(names.where((name) => !componentOrder.contains(name)), isEmpty, reason: 'specimens of no set');
  });
}
