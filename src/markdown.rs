//! A small markdown subset for the Docs page: headings, lists, fenced code, tables, quotes, rules
//! and paragraphs. Pure text in, blocks out - the rendering lives in `app::docs_page`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading { level: u8, text: String },
    Paragraph(String),
    Bullet(String),
    /// A numbered list item: the number as written and the item text.
    Numbered { n: u32, text: String },
    Quote(String),
    /// A fenced code block: the info string after the opening fence and its lines verbatim.
    Code { lang: String, lines: Vec<String> },
    /// A pipe table: the header row and the body rows, cells still with their inline markup.
    Table { header: Vec<String>, rows: Vec<Vec<String>> },
    /// A horizontal rule (`---`, `***`, `___`).
    Rule,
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

pub fn parse(text: &str) -> Vec<Block> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim_end();
        let t = line.trim_start();
        // Fenced code: everything up to the closing fence (or the end of the text) is verbatim.
        if let Some(lang) = fence(t) {
            let mut code = Vec::new();
            i += 1;
            while i < lines.len() && fence(lines[i].trim_start()).is_none() {
                code.push(lines[i].trim_end().to_string());
                i += 1;
            }
            blocks.push(Block::Code { lang: lang.to_string(), lines: code });
            i += 1; // the closing fence
            continue;
        }
        if t.is_empty() {
            blocks.push(Block::Blank);
        } else if let Some(rest) = t.strip_prefix("### ") {
            blocks.push(Block::Heading { level: 3, text: rest.trim().into() });
        } else if let Some(rest) = t.strip_prefix("## ") {
            blocks.push(Block::Heading { level: 2, text: rest.trim().into() });
        } else if let Some(rest) = t.strip_prefix("# ") {
            blocks.push(Block::Heading { level: 1, text: rest.trim().into() });
        } else if t.starts_with('|') {
            // A pipe table: header row, optional |---|---| separator, then the body rows.
            let header = table_cells(t);
            let mut rows = Vec::new();
            if i + 1 < lines.len() && is_table_separator(lines[i + 1]) {
                i += 1;
            }
            while i + 1 < lines.len() && lines[i + 1].trim_start().starts_with('|') {
                i += 1;
                rows.push(table_cells(lines[i]));
            }
            blocks.push(Block::Table { header, rows });
        } else if is_rule(t) {
            blocks.push(Block::Rule);
        } else if let Some((n, rest)) = numbered(t) {
            blocks.push(Block::Numbered { n, text: rest.into() });
        } else if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            blocks.push(Block::Bullet(rest.into()));
        } else if let Some(rest) = t.strip_prefix("> ") {
            blocks.push(Block::Quote(rest.into()));
        } else if t == ">" {
            blocks.push(Block::Quote(String::new()));
        } else {
            blocks.push(Block::Paragraph(t.into()));
        }
        i += 1;
    }
    blocks
}

/// The info string of an opening code fence, if this line is one.
fn fence(line: &str) -> Option<&str> {
    line.trim_start().strip_prefix("```").map(|rest| rest.trim())
}

/// `---`, `***` or `___` (three or more, spaces allowed) on a line of its own.
fn is_rule(line: &str) -> bool {
    let t = line.trim();
    let mut marker = None;
    let mut count = 0;
    for c in t.chars() {
        match c {
            '-' | '*' | '_' => {
                if marker.is_some_and(|m| m != c) {
                    return false;
                }
                marker = Some(c);
                count += 1;
            }
            ' ' => {}
            _ => return false,
        }
    }
    count >= 3
}

/// `1. item` or `1) item` -> the number and the text.
fn numbered(line: &str) -> Option<(u32, &str)> {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = &line[digits..];
    let rest = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") "))?;
    Some((line[..digits].parse().ok()?, rest.trim_start()))
}

/// Splits a table line into trimmed cells. `|` inside `code` spans or written as `\|` stays text.
fn table_cells(line: &str) -> Vec<String> {
    let t = line.trim();
    let inner = t.strip_prefix('|').unwrap_or(t);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut code = false;
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '`' => {
                code = !code;
                cur.push(c);
            }
            '\\' if chars.peek() == Some(&'|') => {
                chars.next();
                cur.push('|');
            }
            '|' if !code => {
                cells.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    cells.push(cur.trim().to_string());
    cells
}

/// The `|---|---|` line under a table header: every cell is dashes, colons or empty.
fn is_table_separator(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('|')
        && table_cells(t)
            .iter()
            .all(|c| c.chars().all(|ch| matches!(ch, '-' | ':' | ' ')))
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
        let blocks = parse("# Title\n\n- one\n  - nested\n> quote\n| a | b |\nplain **bold**\n");
        assert_eq!(blocks[0], Block::Heading { level: 1, text: "Title".into() });
        assert_eq!(blocks[1], Block::Blank);
        assert_eq!(blocks[2], Block::Bullet("one".into()));
        assert_eq!(blocks[3], Block::Bullet("nested".into()));
        assert_eq!(blocks[4], Block::Quote("quote".into()));
        assert_eq!(blocks[5], Block::Table { header: vec!["a".into(), "b".into()], rows: Vec::new() });
        assert_eq!(blocks[6], Block::Paragraph("plain **bold**".into()));
        assert!(matches!(parse("## Sub").as_slice(), [Block::Heading { level: 2, .. }]));
        assert!(matches!(parse("### Deep").as_slice(), [Block::Heading { level: 3, .. }]));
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
        assert_eq!(blocks[1], Block::Blank);
        assert_eq!(blocks[2], Block::Paragraph("after".into()));
        // no separator line: still a table, just without body rows
        assert_eq!(parse("| only |").as_slice(), [Block::Table { header: vec!["only".into()], rows: Vec::new() }]);
        // a pipe inside inline code does not split the cell
        assert_eq!(
            parse("| a | `x | y` |\n|---|---|\n").as_slice(),
            [Block::Table { header: vec!["a".into(), "`x | y`".into()], rows: Vec::new() }]
        );
    }

    #[test]
    fn numbered_lists_and_rules() {
        let blocks = parse("1. first\n2) second\n\n---\n***\n");
        assert_eq!(blocks[0], Block::Numbered { n: 1, text: "first".into() });
        assert_eq!(blocks[1], Block::Numbered { n: 2, text: "second".into() });
        assert_eq!(blocks[2], Block::Blank);
        assert_eq!(blocks[3], Block::Rule);
        assert_eq!(blocks[4], Block::Rule);
        // a dash separator under a table header is not a rule
        assert!(matches!(parse("| a |\n|---|\n").as_slice(), [Block::Table { .. }]));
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
}
