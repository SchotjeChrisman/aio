//! A mail's body as the `Mail` component takes it: HTML.

/// The plain text as HTML: escaped, blank lines between paragraphs, line breaks kept.
// ponytail: the HTML part is stored but shown as its text until there is an HTML
// sanitiser; the `Mail` component's contract asks for sanitised HTML.
pub fn text_to_html(text: &str) -> String {
    let normalised = text.replace("\r\n", "\n");
    normalised
        .split("\n\n")
        .map(str::trim)
        .filter(|paragraph| !paragraph.is_empty())
        .map(|paragraph| format!("<p>{}</p>", escape(paragraph).replace('\n', "<br>")))
        .collect()
}

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markup_in_the_text_stays_text() {
        assert_eq!(
            text_to_html("<img src=\"https://example.org/x\"> & 'more'"),
            "<p>&lt;img src=&quot;https://example.org/x&quot;&gt; &amp; &#39;more&#39;</p>"
        );
    }

    #[test]
    fn keeps_paragraphs_and_line_breaks() {
        assert_eq!(text_to_html("Hi,\r\nsee below.\r\n\r\n\r\nBye\n"), "<p>Hi,<br>see below.</p><p>Bye</p>");
        assert_eq!(text_to_html("\n\n"), "");
    }
}
