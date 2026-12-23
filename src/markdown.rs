//! A small markdown subset for the Docs page: headings, lists, fenced code, tables, quotes and
//! paragraphs. Pure text in, blocks out - the rendering lives in `app::docs_page`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading { level: u8, text: String },
    Paragraph(String),
    Bullet(String),
    Quote(String),
    /// One line inside a fenced code block (the fences themselves are dropped).
    Code(String),
    /// A table row, kept verbatim.
    Table(String),
    Blank,
}

/// One run of a line after inline styling: `code` spans and **bold** text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub code: bool,
    pub bold: bool,
}

pub fn parse(text: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut code = false;
    for line in text.lines() {
        let trimmed = line.trim_end();
        if trimmed.trim_start().starts_with("```") {
            code = !code;
            continue;
        }
        if code {
            blocks.push(Block::Code(line.to_string()));
            continue;
        }
        let t = trimmed.trim_start();
        if t.is_empty() {
            blocks.push(Block::Blank);
        } else if let Some(rest) = t.strip_prefix("### ") {
            blocks.push(Block::Heading { level: 3, text: rest.trim().into() });
        } else if let Some(rest) = t.strip_prefix("## ") {
            blocks.push(Block::Heading { level: 2, text: rest.trim().into() });
        } else if let Some(rest) = t.strip_prefix("# ") {
            blocks.push(Block::Heading { level: 1, text: rest.trim().into() });
        } else if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
            blocks.push(Block::Bullet(rest.into()));
        } else if let Some(rest) = t.strip_prefix("> ") {
            blocks.push(Block::Quote(rest.into()));
        } else if t.starts_with('|') {
            blocks.push(Block::Table(t.into()));
        } else {
            blocks.push(Block::Paragraph(t.into()));
        }
    }
    blocks
}

/// Splits a line into plain, `code` and **bold** runs.
pub fn inline(line: &str) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    let mut buf = String::new();
    let (mut code, mut bold) = (false, false);
    let mut chars = line.chars().peekable();
    let flush = |buf: &mut String, spans: &mut Vec<Span>, code: bool, bold: bool| {
        if !buf.is_empty() {
            spans.push(Span { text: std::mem::take(buf), code, bold });
        }
    };
    while let Some(c) = chars.next() {
        match c {
            '`' => {
                flush(&mut buf, &mut spans, code, bold);
                code = !code;
            }
            '*' if chars.peek() == Some(&'*') => {
                chars.next();
                flush(&mut buf, &mut spans, code, bold);
                bold = !bold;
            }
            _ => buf.push(c),
        }
    }
    flush(&mut buf, &mut spans, code, bold);
    spans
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
        assert_eq!(blocks[5], Block::Table("| a | b |".into()));
        assert_eq!(blocks[6], Block::Paragraph("plain **bold**".into()));
        assert!(matches!(parse("## Sub").as_slice(), [Block::Heading { level: 2, .. }]));
        assert!(matches!(parse("### Deep").as_slice(), [Block::Heading { level: 3, .. }]));
    }

    #[test]
    fn fenced_code_keeps_its_lines_verbatim() {
        let blocks = parse("```rust\n# not a heading\n  let x = 1;\n```\n```\n```\nafter\n");
        let code: Vec<String> = blocks
            .iter()
            .filter_map(|b| match b {
                Block::Code(c) => Some(c.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(code, ["# not a heading", "  let x = 1;"]);
        assert_eq!(blocks.last(), Some(&Block::Paragraph("after".into())));
    }

    #[test]
    fn inline_code_and_bold() {
        assert_eq!(
            inline("run `cargo test` for **all** crates"),
            [
                Span { text: "run ".into(), code: false, bold: false },
                Span { text: "cargo test".into(), code: true, bold: false },
                Span { text: " for ".into(), code: false, bold: false },
                Span { text: "all".into(), code: false, bold: true },
                Span { text: " crates".into(), code: false, bold: false },
            ]
        );
        // an unclosed marker still produces the text
        assert_eq!(inline("a `b"), [Span { text: "a ".into(), code: false, bold: false }, Span { text: "b".into(), code: true, bold: false }]);
        assert_eq!(plain("**bold** and `code`"), "bold and code");
    }
}
