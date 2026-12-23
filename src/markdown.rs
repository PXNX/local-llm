//! CommonMark for the Docs page, parsed with pulldown-cmark: headings, paragraphs, lists,
//! quotes, fenced/indented code, GFM tables and rules. Pure text in, blocks out - the
//! rendering lives in `app::docs_page`.

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading { level: u8, text: String },
    Paragraph(String),
    /// A bullet list item and how deep it is nested (0 = top level).
    Bullet { depth: u8, text: String },
    /// A numbered list item: the number as written, its nesting depth and the item text.
    Numbered { depth: u8, n: u64, text: String },
    Quote(String),
    /// A fenced or indented code block: the info string after the opening fence and its lines verbatim.
    Code { lang: String, lines: Vec<String> },
    /// A pipe table: the header row and the body rows, cells still with their inline markup.
    Table { header: Vec<String>, rows: Vec<Vec<String>> },
    /// A horizontal rule (`---`, `***`, `___`).
    Rule,
    /// Vertical breathing room between blocks; never produced by the CommonMark parser.
    Blank,
}

/// One run of a line after inline styling: `code` spans, **bold** / *italic* text and [links](url).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub code: bool,
    pub bold: bool,
    pub italic: bool,
    /// Target of a `[text](url)` link, exactly as written in the source.
    pub link: Option<String>,
}

/// The state of the table being read, if any.
struct Table {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
    row: Vec<String>,
    in_head: bool,
}

pub fn parse(text: &str) -> Vec<Block> {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    let mut out = Vec::new();
    let mut buf = String::new(); // inline text of the block being read
    let mut items: Vec<String> = Vec::new(); // open list items, innermost last
    let mut item_at: Vec<usize> = Vec::new(); // where each open item started in `out`
    let mut lists: Vec<u64> = Vec::new(); // open lists: 0 = bullet, else the next number
    let mut links: Vec<String> = Vec::new(); // open link/image targets
    let mut quote = 0u32;
    let mut heading: Option<u8> = None;
    let mut code: Option<(String, String)> = None; // info string, text
    let mut table: Option<Table> = None;

    for ev in Parser::new_ext(text, opts) {
        match ev {
            Event::Start(Tag::Paragraph) => buf.clear(),
            Event::End(TagEnd::Paragraph) => {
                let text = std::mem::take(&mut buf);
                if let Some(top) = items.last_mut() {
                    if !text.is_empty() {
                        if !top.is_empty() {
                            top.push(' ');
                        }
                        top.push_str(&text);
                    }
                } else if quote > 0 {
                    out.push(Block::Quote(text));
                } else {
                    out.push(Block::Paragraph(text));
                }
            }
            Event::Start(Tag::Heading { level, .. }) => {
                heading = Some(match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                });
                buf.clear();
            }
            Event::End(TagEnd::Heading(_)) => {
                out.push(Block::Heading { level: heading.unwrap_or(1), text: std::mem::take(&mut buf) });
            }
            Event::Start(Tag::List(start)) => lists.push(start.unwrap_or(0)),
            Event::End(TagEnd::List(_)) => {
                lists.pop();
            }
            Event::Start(Tag::Item) => {
                // tight items have no paragraph events: whatever was read so far belongs to the parent
                if let Some(parent) = items.last_mut() {
                    parent.push_str(&std::mem::take(&mut buf));
                }
                items.push(String::new());
                item_at.push(out.len());
            }
            Event::End(TagEnd::Item) => {
                let mut text = items.pop().unwrap_or_default();
                if text.is_empty() {
                    text = std::mem::take(&mut buf);
                }
                let depth = lists.len().saturating_sub(1) as u8;
                let block = match lists.last_mut() {
                    Some(n) if *n > 0 => {
                        *n += 1;
                        Block::Numbered { depth, n: *n - 1, text }
                    }
                    _ => Block::Bullet { depth, text },
                };
                // items close inside-out, so insert where the item started to keep source order
                let at = item_at.pop().unwrap_or(out.len()).min(out.len());
                out.insert(at, block);
            }
            Event::Start(Tag::BlockQuote(_)) => quote += 1,
            Event::End(TagEnd::BlockQuote(_)) => quote -= 1,
            Event::Start(Tag::CodeBlock(kind)) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(info) => info.split_whitespace().next().unwrap_or("").to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                code = Some((lang, String::new()));
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((lang, body)) = code.take() {
                    let lines = body.lines().map(str::to_string).collect();
                    out.push(Block::Code { lang, lines });
                }
            }
            Event::Start(Tag::Table(_)) => table = Some(Table { header: Vec::new(), rows: Vec::new(), row: Vec::new(), in_head: false }),
            Event::End(TagEnd::Table) => {
                if let Some(t) = table.take() {
                    out.push(Block::Table { header: t.header, rows: t.rows });
                }
            }
            Event::Start(Tag::TableHead) => {
                if let Some(t) = table.as_mut() {
                    t.in_head = true;
                }
            }
            Event::End(TagEnd::TableHead) => {
                if let Some(t) = table.as_mut() {
                    t.header = std::mem::take(&mut t.row);
                    t.in_head = false;
                }
            }
            Event::Start(Tag::TableRow) => {
                if let Some(t) = table.as_mut() {
                    t.row.clear();
                }
            }
            Event::End(TagEnd::TableRow) => {
                if let Some(t) = table.as_mut()
                    && !t.in_head
                {
                    let row = std::mem::take(&mut t.row);
                    t.rows.push(row);
                }
            }
            Event::Start(Tag::TableCell) => buf.clear(),
            Event::End(TagEnd::TableCell) => {
                if let Some(t) = table.as_mut() {
                    let cell = std::mem::take(&mut buf);
                    t.row.push(cell.trim().to_string());
                }
            }
            Event::Start(Tag::Emphasis) => buf.push('*'),
            Event::End(TagEnd::Emphasis) => buf.push('*'),
            Event::Start(Tag::Strong) => buf.push_str("**"),
            Event::End(TagEnd::Strong) => buf.push_str("**"),
            Event::Start(Tag::Link { dest_url, .. }) => {
                buf.push('[');
                links.push(dest_url.to_string());
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                buf.push_str("![");
                links.push(dest_url.to_string());
            }
            Event::End(TagEnd::Link) | Event::End(TagEnd::Image) => {
                if let Some(url) = links.pop() {
                    buf.push_str("](");
                    buf.push_str(&url);
                    buf.push(')');
                }
            }
            Event::Text(t) => match code.as_mut() {
                Some((_, body)) => body.push_str(&t),
                None => push_text(&mut buf, &t),
            },
            Event::Code(c) => {
                buf.push('`');
                buf.push_str(&c);
                buf.push('`');
            }
            Event::SoftBreak | Event::HardBreak => buf.push(' '),
            Event::Rule => out.push(Block::Rule),
            Event::Html(h) | Event::InlineHtml(h) => push_text(&mut buf, &h),
            _ => {}
        }
    }
    out
}

/// Appends a text event, escaping what the inline renderer would read as markup: pulldown
/// hands us resolved literals (`a * b`), but `inline()` must see them as plain text again.
fn push_text(buf: &mut String, text: &str) {
    for c in text.chars() {
        if matches!(c, '\\' | '*' | '_' | '`' | '[' | ']') {
            buf.push('\\');
        }
        buf.push(c);
    }
}

/// Splits a line into plain, `code`, **bold**, *italic* and [link](url) runs.
pub fn inline(line: &str) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    let mut buf = String::new();
    let (mut code, mut bold, mut italic) = (false, false, false);
    let mut rest = line;
    let flush = |buf: &mut String, spans: &mut Vec<Span>, code: bool, bold: bool, italic: bool| {
        if !buf.is_empty() {
            spans.push(Span { text: std::mem::take(buf), code, bold, italic, link: None });
        }
    };
    while let Some(c) = rest.chars().next() {
        let len = c.len_utf8();
        match c {
            '\\' if !code => match rest[len..].chars().next() {
                Some(next) => {
                    buf.push(next);
                    rest = &rest[len + next.len_utf8()..];
                }
                None => {
                    buf.push('\\');
                    rest = &rest[len..];
                }
            },
            '`' => {
                flush(&mut buf, &mut spans, code, bold, italic);
                code = !code;
                rest = &rest[len..];
            }
            '*' if !code && rest[len..].starts_with('*') => {
                flush(&mut buf, &mut spans, code, bold, italic);
                bold = !bold;
                rest = &rest[len * 2..];
            }
            '*' if !code => {
                flush(&mut buf, &mut spans, code, bold, italic);
                italic = !italic;
                rest = &rest[len..];
            }
            '[' if !code => {
                if let Some((text, url, consumed)) = link_at(rest) {
                    flush(&mut buf, &mut spans, code, bold, italic);
                    for mut span in inline(text) {
                        span.bold |= bold;
                        span.italic |= italic;
                        span.link = Some(url.to_string());
                        spans.push(span);
                    }
                    rest = &rest[consumed..];
                } else {
                    buf.push('[');
                    rest = &rest[len..];
                }
            }
            _ => {
                buf.push(c);
                rest = &rest[len..];
            }
        }
    }
    flush(&mut buf, &mut spans, code, bold, italic);
    spans
}

/// `[text](url)` at the start of `s` -> (text, url, bytes consumed).
fn link_at(s: &str) -> Option<(&str, &str, usize)> {
    let bytes = s.as_bytes();
    let mut depth = 0usize;
    for (i, b) in bytes.iter().enumerate() {
        match b {
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth > 0 {
                    continue;
                }
                let after = &s[i + 1..];
                let url = after.strip_prefix('(')?;
                let close = url.find(')')?;
                let (text, url) = (&s[1..i], url[..close].trim());
                if text.is_empty() || url.is_empty() {
                    return None;
                }
                return Some((text, url, i + 2 + close + 1));
            }
            _ => {}
        }
    }
    None
}

/// Plain text of a markdown line, for tooltips and the search index.
pub fn plain(line: &str) -> String {
    inline(line).into_iter().map(|s| s.text).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_lists_and_paragraphs() {
        let blocks = parse("# Title\n\n- one\n  - nested\n\n> quote\n\n| a | b |\n|---|---|\n\nplain **bold**\n");
        assert_eq!(blocks[0], Block::Heading { level: 1, text: "Title".into() });
        assert_eq!(blocks[1], Block::Bullet { depth: 0, text: "one".into() });
        assert_eq!(blocks[2], Block::Bullet { depth: 1, text: "nested".into() });
        assert_eq!(blocks[3], Block::Quote("quote".into()));
        assert_eq!(blocks[4], Block::Table { header: vec!["a".into(), "b".into()], rows: Vec::new() });
        assert_eq!(blocks[5], Block::Paragraph("plain **bold**".into()));
        assert!(matches!(parse("## Sub").as_slice(), [Block::Heading { level: 2, .. }]));
        assert!(matches!(parse("### Deep").as_slice(), [Block::Heading { level: 3, .. }]));
    }

    #[test]
    fn setext_headings_and_thematic_breaks() {
        let blocks = parse("Title\n=====\n\nSub\n---\n\n***\n");
        assert_eq!(blocks[0], Block::Heading { level: 1, text: "Title".into() });
        assert_eq!(blocks[1], Block::Heading { level: 2, text: "Sub".into() });
        assert_eq!(blocks[2], Block::Rule);
    }

    #[test]
    fn fenced_code_keeps_its_lines_verbatim() {
        let blocks = parse("```rust\n# not a heading\n  let x = 1;\n```\n```\n```\nafter\n");
        assert_eq!(
            blocks[0],
            Block::Code { lang: "rust".into(), lines: vec!["# not a heading".into(), "  let x = 1;".into()] }
        );
        assert_eq!(blocks[1], Block::Code { lang: String::new(), lines: Vec::new() });
        assert_eq!(blocks.last(), Some(&Block::Paragraph("after".into())));
        // tildes and four-space indents are fences / code too
        assert!(matches!(parse("~~~\ncode\n~~~\n").as_slice(), [Block::Code { lines, .. }] if lines.join("\n") == "code"));
        assert!(matches!(parse("    indented\n").as_slice(), [Block::Code { lang, lines, .. }] if lang.is_empty() && lines.join("\n") == "indented"));
    }

    #[test]
    fn paragraphs_join_their_lines() {
        let blocks = parse("one line\nand the next\n\nsecond para\n");
        assert_eq!(blocks[0], Block::Paragraph("one line and the next".into()));
        assert_eq!(blocks[1], Block::Paragraph("second para".into()));
    }

    #[test]
    fn tables_parse_header_separator_and_rows() {
        let blocks = parse("| Crate | Path |\n|---|---|\n| core | `src/core` |\n| gui | `src/` |\n\nafter\n");
        assert_eq!(
            blocks[0],
            Block::Table {
                header: vec!["Crate".into(), "Path".into()],
                rows: vec![vec!["core".into(), "`src/core`".into()], vec!["gui".into(), "`src/`".into()]],
            }
        );
        assert_eq!(blocks[1], Block::Paragraph("after".into()));
        // GFM splits cells on every unescaped pipe, even inside code spans; `\|` stays content
        assert_eq!(
            parse("| a | x \\| y |\n|---|---|\n").as_slice(),
            [Block::Table { header: vec!["a".into(), "x | y".into()], rows: Vec::new() }]
        );
    }

    #[test]
    fn numbered_lists_and_rules() {
        let blocks = parse("1. first\n2) second\n\n---\n***\n");
        assert_eq!(blocks[0], Block::Numbered { depth: 0, n: 1, text: "first".into() });
        assert_eq!(blocks[1], Block::Numbered { depth: 0, n: 2, text: "second".into() });
        assert_eq!(blocks[2], Block::Rule);
        assert_eq!(blocks[3], Block::Rule);
        // a list that starts at 3 keeps counting from there
        assert_eq!(
            parse("3. three\n4. four\n")[..2],
            [
                Block::Numbered { depth: 0, n: 3, text: "three".into() },
                Block::Numbered { depth: 0, n: 4, text: "four".into() }
            ]
        );
    }

    #[test]
    fn inline_code_and_bold() {
        assert_eq!(
            inline("run `cargo test` for **all** crates"),
            [
                Span { text: "run ".into(), code: false, bold: false, italic: false, link: None },
                Span { text: "cargo test".into(), code: true, bold: false, italic: false, link: None },
                Span { text: " for ".into(), code: false, bold: false, italic: false, link: None },
                Span { text: "all".into(), code: false, bold: true, italic: false, link: None },
                Span { text: " crates".into(), code: false, bold: false, italic: false, link: None },
            ]
        );
        // an unclosed marker still produces the text
        assert_eq!(
            inline("a `b"),
            [
                Span { text: "a ".into(), code: false, bold: false, italic: false, link: None },
                Span { text: "b".into(), code: true, bold: false, italic: false, link: None }
            ]
        );
        assert_eq!(plain("**bold** and `code`"), "bold and code");
        // a single star is italics, and stays literal inside code
        assert_eq!(
            inline("*slanted* `not *slanted*`"),
            [
                Span { text: "slanted".into(), code: false, bold: false, italic: true, link: None },
                Span { text: " ".into(), code: false, bold: false, italic: false, link: None },
                Span { text: "not *slanted*".into(), code: true, bold: false, italic: false, link: None },
            ]
        );
        // backslash escapes are literal and are not shown
        assert_eq!(plain("2 \\* 3 and \\`code\\`"), "2 * 3 and `code`");
        assert_eq!(inline("\\[not a link\\]")[0].text, "[not a link]");
    }

    #[test]
    fn links_become_spans_and_plain_keeps_the_text() {
        let spans = inline("see [the docs](tools/README.md) and [https://x.y](https://x.y)");
        let links: Vec<(&str, &str)> = spans
            .iter()
            .filter_map(|s| s.link.as_deref().map(|url| (s.text.as_str(), url)))
            .collect();
        assert_eq!(links, [("the docs", "tools/README.md"), ("https://x.y", "https://x.y")]);
        assert_eq!(plain("see [the docs](tools/README.md)"), "see the docs");
        // styled text inside the link keeps its style
        assert_eq!(
            inline("[`code` **bold**](x.md)"),
            [
                Span { text: "code".into(), code: true, bold: false, italic: false, link: Some("x.md".into()) },
                Span { text: " ".into(), code: false, bold: false, italic: false, link: Some("x.md".into()) },
                Span { text: "bold".into(), code: false, bold: true, italic: false, link: Some("x.md".into()) },
            ]
        );
        // an unmatched bracket stays text
        assert_eq!(plain("[not a link"), "[not a link");
    }

    #[test]
    fn commonmark_details_round_trip() {
        // entities are decoded, and a literal star in the text survives the inline round trip
        let blocks = parse("fish &amp; chips 2 * 3\n");
        assert_eq!(blocks[0], Block::Paragraph("fish & chips 2 \\* 3".into()));
        assert_eq!(plain("fish & chips 2 \\* 3"), "fish & chips 2 * 3");
        // a link inside a heading keeps its target
        let blocks = parse("## see [docs](a.md)\n");
        assert_eq!(blocks[0], Block::Heading { level: 2, text: "see [docs](a.md)".into() });
        // quotes keep their paragraphs
        assert_eq!(parse("> one\n>\n> two\n"), [Block::Quote("one".into()), Block::Quote("two".into())]);
    }
}
