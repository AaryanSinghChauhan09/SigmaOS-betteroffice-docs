#![forbid(unsafe_code)]
//! SigmaOS-betteroffice-docs — document CLI.
//!
//! Commands:
//!   new <file> <title>            create document
//!   add <file> <text...>          append paragraph
//!   style <file> <line> bold|italic|plain   restyle paragraph (0-based)
//!   export <file> [md|html|txt]   render document
//!   stats <file>                  title/paragraphs/words
//! Document persists as markdown at <file>.

use betteroffice_docs::{Align, Document, Paragraph};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

fn out(s: &str) {
    let _ = writeln!(std::io::stdout().lock(), "{s}");
}

fn load(path: &PathBuf) -> Document {
    std::fs::read_to_string(path)
        .map(|t| Document::from_markdown(&t))
        .unwrap_or_default()
}

fn save(doc: &Document, path: &PathBuf) -> Result<(), String> {
    std::fs::write(path, doc.to_markdown()).map_err(|e| e.to_string())
}

fn positional(args: &[String]) -> Vec<String> {
    args.iter()
        .filter(|a| !a.starts_with('-'))
        .cloned()
        .collect()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pos = positional(&args);
    if pos.len() < 2 {
        eprintln!("usage: betteroffice-docs new|add|style|export|stats <file> ...");
        return ExitCode::from(2);
    }
    let cmd = pos[0].as_str();
    let file = PathBuf::from(&pos[1]);
    match cmd {
        "new" => {
            let doc = Document {
                title: pos.get(2).cloned().unwrap_or_default(),
                paragraphs: Vec::new(),
            };
            match save(&doc, &file) {
                Ok(()) => {
                    out(&format!("created {}", file.display()));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "add" => {
            if pos.len() < 3 {
                eprintln!("usage: betteroffice-docs add <file> <text...>");
                return ExitCode::from(2);
            }
            let mut doc = load(&file);
            doc.push(Paragraph::new(&pos[2..].join(" ")));
            match save(&doc, &file) {
                Ok(()) => {
                    out("added");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "style" => {
            if pos.len() < 4 {
                eprintln!("usage: betteroffice-docs style <file> <para#> bold|italic|plain");
                return ExitCode::from(2);
            }
            let idx: usize = match pos[2].parse() {
                Ok(n) => n,
                Err(_) => {
                    eprintln!("bad paragraph number");
                    return ExitCode::from(2);
                }
            };
            let mut doc = load(&file);
            let Some(p) = doc.paragraphs.get_mut(idx) else {
                eprintln!("no paragraph {idx}");
                return ExitCode::FAILURE;
            };
            match pos[3].as_str() {
                "bold" => {
                    p.bold = true;
                    p.italic = false;
                }
                "italic" => {
                    p.italic = true;
                    p.bold = false;
                }
                "plain" => {
                    p.bold = false;
                    p.italic = false;
                }
                _ => {
                    eprintln!("style must be bold|italic|plain");
                    return ExitCode::from(2);
                }
            }
            let _ = Align::Left; // keep enum referenced
            match save(&doc, &file) {
                Ok(()) => {
                    out("styled");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "export" => {
            let doc = load(&file);
            let fmt = pos.get(2).map(String::as_str).unwrap_or("md");
            match fmt {
                "md" | "markdown" => print!("{}", doc.to_markdown()),
                "html" => print!("{}", doc.to_html()),
                "txt" | "text" => print!("{}", doc.to_text()),
                _ => {
                    eprintln!("format must be md|html|txt");
                    return ExitCode::from(2);
                }
            }
            ExitCode::SUCCESS
        }
        "stats" => {
            let doc = load(&file);
            out(&format!(
                "title={:?} paragraphs={} words={}",
                doc.title,
                doc.para_count(),
                doc.word_count()
            ));
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {cmd}");
            ExitCode::from(2)
        }
    }
}
