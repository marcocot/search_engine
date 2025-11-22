use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub doc_id: u32,
    pub path: String,
    pub score: f32,
    pub snippet: String,
}

/// Builds a snippet around the first match position
pub fn build_snippet(text: &str, positions: &[usize]) -> String {
    if positions.is_empty() || text.is_empty() {
        return String::new();
    }

    let pos = *positions.iter().min().unwrap_or(&0);
    let context = 60; // characters before and after
    let start = pos.saturating_sub(context);
    let end = (pos + context).min(text.len());

    let snippet = &text[start..end];

    let mut s = String::new();
    if start > 0 {
        s.push_str("...");
    }
    s.push_str(snippet);
    if end < text.len() {
        s.push_str("...");
    }
    s
}
