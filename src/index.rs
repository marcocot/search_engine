use crate::btree::BTreeMap;
use crate::search::SearchResult;
use crate::text::{tokenize_query, tokenize_with_positions};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Posting {
    pub doc_id: u32,
    pub positions: Vec<usize>, // positions in byte within the text
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: u32,
    pub path: String,
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InvertedIndex {
    pub docs: Vec<Document>,
    pub terms: BTreeMap<String, Vec<Posting>>,
}

impl Default for InvertedIndex {
    fn default() -> Self {
        Self {
            docs: Vec::new(),
            terms: BTreeMap::new(),
        }
    }
}

impl InvertedIndex {
    pub fn add_document(&mut self, path: String, text: String) {
        let doc_id = self.docs.len() as u32;
        let doc = Document {
            id: doc_id,
            path,
            text: text.clone(),
        };
        self.docs.push(doc);

        let tokens = tokenize_with_positions(&text);

        let mut local: HashMap<String, Vec<usize>> = HashMap::new();
        for pt in tokens {
            local.entry(pt.token).or_default().push(pt.byte_start);
        }

        for (term, positions) in local {
            let mut postings = match self.terms.get(&term) {
                Some(existing) => existing.clone(),
                None => Vec::new(),
            };

            postings.push(Posting { doc_id, positions });
            self.terms.insert(term, postings);
        }
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<SearchResult> {
        let query_terms = tokenize_query(query);
        if query_terms.is_empty() {
            return Vec::new();
        }

        let doc_count = self.docs.len() as f32;
        let mut doc_scores: HashMap<u32, (f32, Vec<usize>)> = HashMap::new();

        for term in query_terms.iter() {
            let postings = match self.terms.get(term) {
                Some(p) => p,
                None => continue,
            };

            let df = postings.len() as f32;
            if df == 0.0 {
                continue;
            }

            let idf = ((doc_count + 1.0) / (df + 1.0)).ln() + 1.0;

            for posting in postings {
                let tf = posting.positions.len() as f32;
                let score_contrib = tf * idf;
                let entry = doc_scores
                    .entry(posting.doc_id)
                    .or_insert((0.0, Vec::new()));
                entry.0 += score_contrib;
                entry.1.extend_from_slice(&posting.positions);
            }
        }

        let mut results: Vec<SearchResult> = doc_scores
            .into_iter()
            .map(|(doc_id, (score, positions))| {
                let doc = &self.docs[doc_id as usize];
                let snippet = crate::search::build_snippet(&doc.text, &positions);
                SearchResult {
                    doc_id,
                    path: doc.path.clone(),
                    score,
                    snippet,
                }
            })
            .collect();

        results.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        results.truncate(limit);
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_document_populates_docs_and_terms() {
        let mut index = InvertedIndex::default();

        index.add_document("test1.txt".to_string(), "hello world hello".to_string());

        // Must be one document
        assert_eq!(index.docs.len(), 1);
        let doc = &index.docs[0];
        assert_eq!(doc.id, 0);
        assert_eq!(doc.path, "test1.txt");
        assert_eq!(doc.text, "hello world hello");

        // Hello must exist in the index
        let postings_hello = index
            .terms
            .get(&"hello".to_owned())
            .expect("expected postings for term 'hello'");

        // only one document contains "hello"
        assert_eq!(postings_hello.len(), 1);
        let posting = &postings_hello[0];
        assert_eq!(posting.doc_id, 0);

        // "hello" appears 2 times
        assert_eq!(posting.positions.len(), 2);

        // "world" appears 1 time
        let postings_world = index
            .terms
            .get(&"world".to_owned())
            .expect("expected postings for term 'world'");
        assert_eq!(postings_world.len(), 1);
        assert_eq!(postings_world[0].doc_id, 0);
        assert_eq!(postings_world[0].positions.len(), 1);
    }

    #[test]
    fn search_returns_result_for_matching_term() {
        let mut index = InvertedIndex::default();

        index.add_document(
            "test1.txt".to_string(),
            "Hello world, this is a simple test with hello again.".to_string(),
        );

        let results = index.search("hello", 10);

        // must find only one document
        assert_eq!(results.len(), 1);
        let res = &results[0];
        assert_eq!(res.doc_id, 0);
        assert_eq!(res.path, "test1.txt");

        // Snippet must not be empty and must come from the original text
        assert!(!res.snippet.is_empty());
        assert!(index.docs[0].text.contains(&res.snippet.replace("...", "")));
    }

    #[test]
    fn search_returns_empty_for_unknown_term() {
        let mut index = InvertedIndex::default();

        index.add_document(
            "doc.txt".to_string(),
            "Some random content here.".to_string(),
        );

        let results = index.search("nonexistentterm", 10);
        assert!(results.is_empty());
    }

    #[test]
    fn search_orders_results_by_score() {
        let mut index = InvertedIndex::default();

        // doc 0: "apple" appears 3 times
        index.add_document(
            "doc1.txt".to_string(),
            "apple apple apple banana".to_string(),
        );

        // doc 1: "apple" appears 1 time
        index.add_document(
            "doc2.txt".to_string(),
            "apple banana banana banana".to_string(),
        );

        // doc 3: "apple" appears 0 time
        index.add_document("doc3.txt".to_string(), "only banana here".to_string());

        let results = index.search("apple", 10);

        // Only the first two documents contain "apple"
        assert_eq!(results.len(), 2);

        // The document with more occurrences of "apple" should be first
        assert_eq!(results[0].path, "doc1.txt");
        assert_eq!(results[1].path, "doc2.txt");

        // Score decreasing
        assert!(results[0].score > results[1].score);
    }

    #[test]
    fn search_respects_limit() {
        let mut index = InvertedIndex::default();

        index.add_document("d1.txt".to_string(), "apple apple".to_string());
        index.add_document("d2.txt".to_string(), "apple".to_string());
        index.add_document("d3.txt".to_string(), "apple".to_string());

        let results = index.search("apple", 2);
        assert_eq!(results.len(), 2);
    }
}
