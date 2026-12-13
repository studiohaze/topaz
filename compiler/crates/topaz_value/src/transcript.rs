//! Transcript comparison with LF-normalized line endings.
//! An empty expected fault message matches any message; other messages match exactly.

/// Normalizes CRLF/CR line endings to LF.
pub fn normalize_lf(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// Exact text equality under LF normalization.
pub fn same_text(expected: &str, got: &str) -> bool {
    normalize_lf(expected) == normalize_lf(got)
}

/// Fault-message matching: EXACT under LF normalization; an empty
/// expectation pins only the code.
pub fn message_matches(expected: &str, got: &str) -> bool {
    expected.is_empty() || same_text(expected, got)
}

/// Splits a golden transcript sidecar into expected lines: the file
/// is LF-normalized, one trailing newline is tolerated, and an
/// empty file means an empty transcript.
pub fn transcript_lines(golden: &str) -> Vec<String> {
    let normalized = normalize_lf(golden);
    if normalized.is_empty() {
        return Vec::new();
    }
    normalized
        .strip_suffix('\n')
        .unwrap_or(&normalized)
        .split('\n')
        .map(str::to_string)
        .collect()
}
