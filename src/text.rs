use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionedToken {
    pub token: String,
    pub byte_start: usize,
}

const STOPWORDS: &[&str] = &["the", "a", "an", "and", "or", "of", "to", "in"];

pub fn tokenize_with_positions(text: &str) -> Vec<PositionedToken> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut current_start: Option<usize> = None;

    for (i, c) in text.char_indices() {
        if c.is_alphanumeric() {
            if current.is_empty() {
                current_start = Some(i);
            }
            current.push(c.to_ascii_lowercase());
        } else if !current.is_empty() {
            if let Some(start) = current_start {
                let stemmed = stem(&current);
                if !stemmed.is_empty() && !STOPWORDS.contains(&stemmed.as_str()) {
                    tokens.push(PositionedToken {
                        token: stemmed,
                        byte_start: start,
                    });
                }
            }
            current.clear();
            current_start = None;
        }
    }

    if !current.is_empty() {
        if let Some(start) = current_start {
            let stemmed = stem(&current);
            if !stemmed.is_empty() && !STOPWORDS.contains(&stemmed.as_str()) {
                tokens.push(PositionedToken {
                    token: stemmed,
                    byte_start: start,
                });
            }
        }
    }

    tokens
}

// Remove suffixes from English words
pub fn stem(token: &str) -> String {
    let mut t = token.to_ascii_lowercase();
    for suffix in ["ing", "ed", "ly", "es"].iter() {
        if t.len() > suffix.len() + 2 && t.ends_with(suffix) {
            t.truncate(t.len() - suffix.len());
            break;
        }
    }
    t
}

/// Tokenize and stem a query (without positions)
pub fn tokenize_query(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();

    for c in text.chars() {
        if c.is_alphanumeric() {
            current.push(c.to_ascii_lowercase());
        } else if !current.is_empty() {
            let s = stem(&current);
            if !s.is_empty() && !STOPWORDS.contains(&s.as_str()) {
                tokens.push(s);
            }
            current.clear();
        }
    }

    if !current.is_empty() {
        let s = stem(&current);
        if !s.is_empty() && !STOPWORDS.contains(&s.as_str()) {
            tokens.push(s);
        }
    }

    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stem_removes_common_suffixes() {
        assert_eq!(stem("running"), "runn");
        assert_eq!(stem("tested"), "test");
        assert_eq!(stem("quickly"), "quick");
        assert_eq!(stem("classes"), "class");
        assert_eq!(stem("words"), "words");
    }

    #[test]
    fn stem_does_not_over_shorten_short_words() {
        assert_eq!(stem("is"), "is");
        assert_eq!(stem("as"), "as");
        assert_eq!(stem("to"), "to");
    }

    #[test]
    fn tokenize_with_positions_basic() {
        let text = "Hello world";
        let tokens = tokenize_with_positions(text);

        // we should get two tokens: "hello" and "world"
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].token, "hello");
        assert_eq!(tokens[1].token, "world");

        // Byte positions: "Hello" starts at 0, "world" starts at 6
        assert_eq!(tokens[0].byte_start, 0);
        assert_eq!(tokens[1].byte_start, 6);
    }

    #[test]
    fn tokenize_with_positions_ignores_punctuation_and_stopwords() {
        let text = "The quick, brown fox jumps over the lazy dog.";
        let tokens = tokenize_with_positions(text);

        // "the" is a stopword and should be removed
        // Expected list after simple stemming: "quick", "brown", "fox", "jump", "over", "lazy", "dog"
        let collected: Vec<String> = tokens.iter().map(|t| t.token.clone()).collect();

        assert!(collected.contains(&"quick".to_string()));
        assert!(collected.contains(&"brown".to_string()));
        assert!(collected.contains(&"fox".to_string()));
        assert!(collected.contains(&"jumps".to_string()));
        assert!(collected.contains(&"over".to_string()));
        assert!(collected.contains(&"lazy".to_string()));
        assert!(collected.contains(&"dog".to_string()));
        assert!(!collected.contains(&"the".to_string()));
    }

    #[test]
    fn tokenize_query_basic() {
        let query = "Hello, world! This is a test.";
        let tokens = tokenize_query(query);

        assert_eq!(
            tokens,
            vec![
                "hello".to_string(),
                "world".to_string(),
                "this".to_string(),
                "is".to_string(),
                "test".to_string(),
            ]
        );
    }

    #[test]
    fn tokenize_query_applies_stemming_and_removes_stopwords() {
        let query = "The Running Tests in the class";
        let tokens = tokenize_query(query);

        assert_eq!(
            tokens,
            vec!["runn".to_string(), "tests".to_string(), "class".to_string(),]
        );
    }

    #[test]
    fn tokenize_query_empty_or_only_stopwords_returns_empty_vec() {
        let q1 = "";
        let q2 = "the and or in of to a an";

        let t1 = tokenize_query(q1);
        let t2 = tokenize_query(q2);

        assert!(t1.is_empty());
        assert!(t2.is_empty());
    }
}
