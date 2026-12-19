import 'package:aio_client/components/content/html_text.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('each <p> becomes a paragraph and <br> a line break', () {
    expect(htmlParagraphs('<p>Hi,<br>see below.</p><p>Bye</p>'), ['Hi,\nsee below.', 'Bye']);
  });

  test('entities are decoded once, so escaped markup shows as the text it was', () {
    expect(htmlParagraphs('<p>&lt;img src=&quot;x&quot;&gt; &amp;amp; &#39;a&#39; &#x2764; &nbsp;</p>'), [
      '<img src="x"> &amp; \'a\' \u2764 \u00A0'.trim(),
    ]);
  });

  test('every other tag is dropped and never shown', () {
    expect(htmlParagraphs('<div class="x"><P>One <b>bold</b> <a href="https://example.org">link</a></P></div>'), [
      'One bold link',
    ]);
    expect(htmlParagraphs('<p>a<BR/>b<br />c</p>'), ['a\nb\nc']);
  });

  test('source whitespace collapses as HTML does; empty paragraphs vanish', () {
    expect(htmlParagraphs('<p>  one\n  two  </p>\n<p> </p><p>three</p>'), ['one two', 'three']);
    expect(htmlParagraphs(''), isEmpty);
  });

  test('unknown and impossible entities do not break the text', () {
    expect(htmlParagraphs('<p>&bogus; &#0; &#xD800; &#x110000;</p>'), ['&bogus; \uFFFD \uFFFD \uFFFD']);
  });
}
