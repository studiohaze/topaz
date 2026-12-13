//! Plain-text and JSON diagnostic rendering.
//!
//! Locations use 1-based lines and Unicode scalar columns. Caret alignment
//! does not account for the display width of wide glyphs.

use std::fmt::Write as _;

use crate::diagnostic::{Diagnostic, Label};
use crate::source_map::SourceMap;

/// Renders one diagnostic to plain text.
///
/// Shape:
///
/// ```text
/// error[TPZ2001]: expected an expression
///  --> demo.tpz:2:9
///   |
/// 2 | let x =
///   |         ^ expected an expression
///   = note: assignments are statements in Topaz
/// ```
pub fn render(diag: &Diagnostic, map: &SourceMap) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{}[{}]: {}",
        diag.severity.as_str(),
        diag.code,
        diag.message
    );

    // Gutter width: widest line number across every rendered label.
    let width = std::iter::once(&diag.primary)
        .chain(diag.secondary.iter())
        .map(|l| map.file(l.span.file).line_col(l.span.lo).line)
        .max()
        .map(|line| line.to_string().len())
        .unwrap_or(1);

    render_label(&mut out, map, &diag.primary, '^', width);
    for label in &diag.secondary {
        render_label(&mut out, map, label, '-', width);
    }
    for note in &diag.notes {
        let _ = writeln!(out, "{:width$} = note: {note}", "");
    }
    out
}

/// Render a diagnostic as a single-line JSON object — the machine-readable form
/// the data-oriented `Diagnostic` was designed for (CDR-001 §5: "JSON/LSP
/// later"). Field order is STABLE; positions are 1-based line/column resolved
/// through the source map, and each label exposes the start plus the exclusive
/// end. Zero-dependency: built by hand (no serde), so the output is fixed and
/// deterministic.
pub fn render_json(diag: &Diagnostic, map: &SourceMap) -> String {
    let mut s = String::from("{\"code\":");
    push_json_string(&mut s, diag.code.as_str());
    s.push_str(",\"severity\":");
    push_json_string(&mut s, diag.severity.as_str());
    s.push_str(",\"message\":");
    push_json_string(&mut s, &diag.message);
    s.push_str(",\"primary\":");
    push_label_json(&mut s, map, &diag.primary);
    s.push_str(",\"secondary\":[");
    for (i, l) in diag.secondary.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        push_label_json(&mut s, map, l);
    }
    s.push_str("],\"notes\":[");
    for (i, n) in diag.notes.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        push_json_string(&mut s, n);
    }
    s.push_str("]}");
    s
}

/// One label as `{"file","line","col","endLine","endCol","lo","hi","message"}`.
/// `file` is the span's source name (multi-module diagnostics resolve to their
/// own file); `line`/`col` are 1-based with `endCol` the column AFTER the span's
/// last scalar (exclusive); `lo`/`hi` are the raw byte offsets (so an LSP adapter
/// can recompute UTF-16 columns without scalar/byte ambiguity).
fn push_label_json(s: &mut String, map: &SourceMap, label: &Label) {
    let file = map.file(label.span.file);
    let start = file.line_col(label.span.lo);
    let end = file.line_col(label.span.hi);
    s.push_str("{\"file\":");
    push_json_string(s, file.name());
    let _ = write!(
        s,
        ",\"line\":{},\"col\":{},\"endLine\":{},\"endCol\":{},\"lo\":{},\"hi\":{},\"message\":",
        start.line, start.col, end.line, end.col, label.span.lo, label.span.hi
    );
    push_json_string(s, &label.message);
    s.push('}');
}

/// Append `raw` as a JSON string literal (RFC 8259 escaping; control chars
/// below U+0020 as lowercase `\uXXXX`).
fn push_json_string(s: &mut String, raw: &str) {
    s.push('"');
    for c in raw.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(s, "\\u{:04x}", c as u32);
            }
            c => s.push(c),
        }
    }
    s.push('"');
}

fn render_label(out: &mut String, map: &SourceMap, label: &Label, mark: char, width: usize) {
    let file = map.file(label.span.file);
    let pos = file.line_col(label.span.lo);
    let line_text = file.line_text(pos.line);

    let _ = writeln!(
        out,
        "{:width$}--> {}:{}:{}",
        "",
        file.name(),
        pos.line,
        pos.col
    );
    let _ = writeln!(out, "{:width$} |", "");
    let _ = writeln!(out, "{:>width$} | {line_text}", pos.line);

    // Underline: from the label's start column to its end within this
    // line (multi-line spans underline to the end of the first line —
    // best-effort per CDR-001 §5). Always at least one mark.
    let pad = (pos.col - 1) as usize;
    let end = file.line_col(label.span.hi);
    let marks = if end.line == pos.line {
        ((end.col - pos.col) as usize).max(1)
    } else {
        line_text.chars().count().saturating_sub(pad).max(1)
    };
    let underline: String = std::iter::repeat_n(mark, marks).collect();
    let _ = write!(out, "{:width$} | {:pad$}{underline}", "", "");
    if label.message.is_empty() {
        out.push('\n');
    } else {
        let _ = writeln!(out, " {}", label.message);
    }
}
