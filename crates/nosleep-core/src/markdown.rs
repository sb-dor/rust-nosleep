//! Markdown -> safe HTML for story bodies and comments.
//!
//! Reddit text is untrusted. pulldown-cmark passes raw HTML through and does not filter
//! link schemes, so this module (1) turns raw HTML into plain escaped text, (2) allows
//! only http(s)/mailto links, (3) drops images (shows their alt text). The result is
//! safe to inject with `dangerous_inner_html`.

use pulldown_cmark::{html, CowStr, Event, Options, Parser, Tag, TagEnd};

fn safe_href(href: &str) -> bool {
    let h = href.trim().to_ascii_lowercase();
    h.starts_with("http://") || h.starts_with("https://") || h.starts_with("mailto:")
}

pub fn to_safe_html(markdown: &str) -> String {
    let opts = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES;
    let mut image_depth = 0u32;
    let events = Parser::new_ext(markdown, opts).filter_map(|ev| match ev {
        // Raw HTML becomes literal text; the HTML writer escapes it.
        Event::Html(h) | Event::InlineHtml(h) => Some(Event::Text(h)),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => {
            let dest: CowStr = if safe_href(&dest_url) {
                dest_url
            } else {
                CowStr::from("#")
            };
            Some(Event::Start(Tag::Link {
                link_type,
                dest_url: dest,
                title,
                id,
            }))
        }
        // Images: keep only the alt text (the events between Start and End).
        Event::Start(Tag::Image { .. }) => {
            image_depth += 1;
            None
        }
        Event::End(TagEnd::Image) => {
            image_depth = image_depth.saturating_sub(1);
            None
        }
        other => Some(other),
    });
    let mut out = String::with_capacity(markdown.len() * 2);
    html::push_html(&mut out, events);
    // Links must not replace the app's own page. Raw HTML was escaped above, so the only
    // `<a href=` in `out` are the ones the Markdown writer produced.
    out.replace(
        "<a href=",
        "<a target=\"_blank\" rel=\"noopener noreferrer\" href=",
    )
}

/// Plain text of a Markdown body (no formatting, no HTML), for card previews.
pub fn plain_text(markdown: &str) -> String {
    let mut out = String::new();
    for ev in Parser::new(markdown) {
        match ev {
            Event::Text(t) | Event::Code(t) => out.push_str(&t),
            Event::SoftBreak
            | Event::HardBreak
            | Event::End(TagEnd::Paragraph | TagEnd::Item | TagEnd::Heading(_))
                if !out.ends_with(' ') =>
            {
                out.push(' ');
            }
            _ => {}
        }
    }
    out.trim().to_owned()
}

/// Cuts to at most `max` user-perceived characters (graphemes, not bytes or code
/// points: an emoji with a skin tone must not be split) and adds an ellipsis.
pub fn truncate_graphemes(text: &str, max: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    let mut it = text.graphemes(true);
    let head: String = it.by_ref().take(max).collect();
    if it.next().is_some() {
        format!("{}…", head.trim_end())
    } else {
        head
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_basic_markdown() {
        let h = to_safe_html("It was **bad**.\n\n- one\n- two");
        assert!(h.contains("<strong>bad</strong>"));
        assert!(h.contains("<li>one</li>"));
    }

    #[test]
    fn raw_html_is_escaped() {
        let h = to_safe_html("<script>alert(1)</script> and <img src=x onerror=alert(1)>");
        assert!(!h.contains("<script"), "{h}");
        assert!(!h.contains("<img"), "{h}");
        assert!(h.contains("&lt;script&gt;"), "{h}");
    }

    #[test]
    fn dangerous_link_schemes_are_neutralised() {
        for md in [
            "[x](javascript:alert(1))",
            "[x](JaVaScRiPt:alert(1))",
            "[x](data:text/html,hi)",
            "[x](vbscript:x)",
        ] {
            let h = to_safe_html(md);
            assert!(!h.to_lowercase().contains("javascript:"), "{md} -> {h}");
            assert!(!h.contains("data:"), "{md} -> {h}");
            assert!(h.contains("href=\"#\""), "{md} -> {h}");
        }
        assert!(to_safe_html("[ok](https://example.com)").contains("href=\"https://example.com\""));
        let h = to_safe_html("[ok](https://example.com)");
        assert!(h.contains("rel=\"noopener noreferrer\"") && h.contains("target=\"_blank\""));
        // A literal "<a href=" typed by the author stays escaped text, not a tag.
        let t = to_safe_html("<a href=\"https://x.y\">hi</a>");
        assert!(!t.contains("<a target"), "{t}");
    }

    #[test]
    fn images_become_alt_text() {
        let h = to_safe_html("![a cat](https://x.test/c.png)");
        assert!(!h.contains("<img"), "{h}");
        assert!(h.contains("a cat"), "{h}");
    }

    #[test]
    fn plain_text_strips_formatting() {
        assert_eq!(
            plain_text("It was **bad**.\n\n- one\n- two"),
            "It was bad. one two"
        );
        assert_eq!(plain_text("<b>x</b>"), "x");
    }

    #[test]
    fn truncation_respects_graphemes() {
        assert_eq!(truncate_graphemes("hello", 10), "hello");
        assert_eq!(truncate_graphemes("hello world", 5), "hello…");
        // family emoji is ONE grapheme made of 7 code points
        let fam = "👨‍👩‍👧";
        assert_eq!(
            truncate_graphemes(&format!("{fam}{fam}{fam}"), 2),
            format!("{fam}{fam}…")
        );
        assert_eq!(truncate_graphemes("привет мир", 6), "привет…");
    }
}
