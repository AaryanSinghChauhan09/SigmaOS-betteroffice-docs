#![forbid(unsafe_code)]
/// BetterOffice Docs: document model with paragraphs, inline styles, export.
#[derive(Debug, Clone, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
    Justify,
}

#[derive(Debug, Clone)]
pub struct Paragraph {
    pub text: String,
    pub align: Align,
    pub bold: bool,
    pub italic: bool,
}

impl Paragraph {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.into(),
            align: Align::Left,
            bold: false,
            italic: false,
        }
    }

    pub fn word_count(&self) -> usize {
        self.text.split_whitespace().count()
    }

    pub fn to_html(&self) -> String {
        let mut s = self.text.clone();
        if self.bold {
            s = format!("<b>{}</b>", s);
        }
        if self.italic {
            s = format!("<i>{}</i>", s);
        }
        s
    }
}

#[derive(Debug, Default)]
pub struct Document {
    pub title: String,
    pub paragraphs: Vec<Paragraph>,
}

impl Document {
    pub fn push(&mut self, p: Paragraph) {
        self.paragraphs.push(p);
    }
    pub fn word_count(&self) -> usize {
        self.paragraphs.iter().map(|p| p.word_count()).sum()
    }
    pub fn para_count(&self) -> usize {
        self.paragraphs.len()
    }
}

impl Document {
    /// Render the whole document as HTML.
    pub fn to_html(&self) -> String {
        let mut out = String::new();
        if !self.title.is_empty() {
            out.push_str(&format!("<h1>{}</h1>\n", escape_html(&self.title)));
        }
        for p in &self.paragraphs {
            let align = match p.align {
                Align::Left => "",
                Align::Center => " center",
                Align::Right => " right",
                Align::Justify => " justify",
            };
            out.push_str(&format!(
                "<p style=\"text-align:{}\">{}</p>\n",
                align.trim(),
                p.to_html()
            ));
        }
        out
    }

    /// Render as plain text: title line, blank-line-separated paragraphs.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        if !self.title.is_empty() {
            out.push_str(&self.title);
            out.push_str("\n\n");
        }
        for (i, p) in self.paragraphs.iter().enumerate() {
            if i > 0 {
                out.push_str("\n\n");
            }
            out.push_str(&p.text);
        }
        out
    }

    /// Parse a minimal markdown-ish document:
    /// `# Title` first line, paragraphs separated by blank lines,
    /// `**bold**` and `*italic*` inline marks, `> ` prefix ignored.
    pub fn from_markdown(text: &str) -> Self {
        let mut doc = Document::default();
        let mut title_set = false;
        let mut para = String::new();
        let flush = |doc: &mut Document, para: &mut String| {
            if !para.trim().is_empty() {
                let (text, bold, italic) = parse_inline(para.trim());
                let mut p = Paragraph::new(&text);
                p.bold = bold;
                p.italic = italic;
                doc.push(p);
                para.clear();
            }
        };
        for line in text.lines() {
            let line = line.trim_end();
            if !title_set && line.starts_with("# ") {
                doc.title = line[2..].trim().to_string();
                title_set = true;
                continue;
            }
            if line.trim().is_empty() {
                flush(&mut doc, &mut para);
            } else {
                if !para.is_empty() {
                    para.push(' ');
                }
                para.push_str(line.trim_start_matches("> ").trim());
            }
        }
        flush(&mut doc, &mut para);
        doc
    }

    /// Serialize to the same minimal markdown `from_markdown` reads.
    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        if !self.title.is_empty() {
            out.push_str(&format!("# {}\n\n", self.title));
        }
        for (i, p) in self.paragraphs.iter().enumerate() {
            if i > 0 {
                out.push_str("\n\n");
            }
            let mut text = p.text.clone();
            if p.bold {
                text = format!("**{text}**");
            }
            if p.italic {
                text = format!("*{text}*");
            }
            out.push_str(&text);
        }
        out
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Extract `**bold**`/`*italic*` marks from a paragraph: returns
/// (plain_text, had_bold, had_italic).
fn parse_inline(s: &str) -> (String, bool, bool) {
    let mut bold = s.contains("**");
    let mut italic = s.contains('*') && !bold;
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '*' {
            if chars.peek() == Some(&'*') {
                chars.next();
                bold = true;
            } else {
                italic = true;
            }
            continue;
        }
        out.push(c);
    }
    (out, bold, italic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paragraph_word_count_aaa() {
        let p = Paragraph::new("hello world foo");
        assert_eq!(p.word_count(), 3);
    }

    #[test]
    fn test_bold_paragraph_to_html_aaa() {
        let mut p = Paragraph::new("sigma");
        p.bold = true;
        assert_eq!(p.to_html(), "<b>sigma</b>");
    }

    #[test]
    fn test_document_total_word_count_aaa() {
        let mut doc = Document::default();
        doc.push(Paragraph::new("one two"));
        doc.push(Paragraph::new("three"));
        assert_eq!(doc.word_count(), 3);
    }

    #[test]
    fn test_document_para_count_aaa() {
        let mut doc = Document::default();
        doc.push(Paragraph::new("a"));
        doc.push(Paragraph::new("b"));
        assert_eq!(doc.para_count(), 2);
    }
}
