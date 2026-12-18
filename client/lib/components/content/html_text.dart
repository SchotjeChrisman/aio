/// A mail body's HTML as plain text: paragraphs from `<p>`, line breaks from `<br>`,
/// entities decoded and every other tag dropped, so no tag ever shows.
// ponytail: text only until the HTML sanitiser comes (SPEC 5.4: the Mail component draws
// sanitised HTML with remote images blocked); then the body is drawn as HTML.
library;

final _whitespace = RegExp(r'\s+');
final _paragraphEnd = RegExp(r'</p\s*>', caseSensitive: false);
final _lineBreak = RegExp(r'<br\s*/?>', caseSensitive: false);
final _tag = RegExp(r'<[^>]*>');
final _entity = RegExp(r'&(#[0-9]+|#[xX][0-9a-fA-F]+|[a-zA-Z]+);');
const _paragraphGap = '\n\n';
const _replacementCharacter = 0xFFFD;
const _lastCodePoint = 0x10FFFF;

const _namedEntities = {'amp': '&', 'lt': '<', 'gt': '>', 'quot': '"', 'apos': "'", 'nbsp': '\u00A0'};

String htmlAsText(String html) => html
    .replaceAll(_whitespace, ' ')
    .split(_paragraphEnd)
    .map(_paragraphText)
    .where((paragraph) => paragraph.isNotEmpty)
    .join(_paragraphGap);

String _paragraphText(String html) {
  final text = _decodeEntities(html.replaceAll(_lineBreak, '\n').replaceAll(_tag, ''));
  return text.split('\n').map((line) => line.trim()).join('\n').trim();
}

/// An entity this does not know stays as it was written.
String _decodeEntities(String text) => text.replaceAllMapped(_entity, (match) {
  final name = match[1]!;
  if (!name.startsWith('#')) return _namedEntities[name] ?? match[0]!;
  final isHex = name.length > 1 && (name[1] == 'x' || name[1] == 'X');
  final codePoint = int.tryParse(isHex ? name.substring(2) : name.substring(1), radix: isHex ? 16 : 10);
  return String.fromCharCode(_isCharacter(codePoint) ? codePoint! : _replacementCharacter);
});

bool _isCharacter(int? codePoint) =>
    codePoint != null &&
    codePoint > 0 &&
    codePoint <= _lastCodePoint &&
    !(codePoint >= 0xD800 && codePoint <= 0xDFFF);
