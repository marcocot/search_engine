# Mini Full-Text Search Engine

This project is a small, self-contained full-text search engine written in Rust, built for educational purposes only.  
It demonstrates the core components of a real search engine:

- tokenization  
- stemming  
- stop-word removal  
- inverted index construction  
- storage of the index on disk  
- custom B-Tree implementation for term lookup  
- simple TF-IDF-style scoring  

It is not designed for production use. The goal is to understand how full-text indexing works under the hood, without relying on external libraries or databases.

<p align="center">
  <img src="examples/demo.gif" alt="Demo" />
</p>

## Features

- Index plain .txt documents
- Store documents and terms in a custom inverted index
- Terms stored in a hand-written B-Tree
- Basic stemming and tokenization
- Simple TF-IDF-like search scoring
- Snippet extraction around matched terms
- Persistence layer using Bincode v2
- Fully covered by unit tests:
  - btree
  - storage
  - text
  - index

# What Is an Inverted Index?

An inverted index is the core data structure behind most search engines.  
Instead of storing documents and searching them linearly, the index inverts the relationship:

term → list of documents containing that term

In this project, each term maps to a list of postings:

```
struct Posting {
    doc_id: u32,
    positions: Vec<usize>,
}
```

This allows fast lookup:
- searching for a term jumps directly to the documents that contain it  
- stored byte positions allow snippet reconstruction

# What Is a B-Tree?

A B-Tree is a balanced search tree widely used in databases and filesystems.  
Its properties:

- nodes contain multiple keys  
- balanced height  
- fast insertion and lookup  
- disk-friendly structure  
- O(log n) access time  

In this project, a simplified B-Tree is implemented manually to show how terms can be efficiently stored.

## How the B-Tree Works Conceptually

The B-Tree keeps all keys (in this case, terms) sorted and stored in nodes that can hold multiple keys and children.  
When a node becomes full, it is split in two and the middle key is promoted to the parent.  
This keeps the tree shallow and balanced: the number of levels grows very slowly with the number of keys, so lookups and insertions stay fast.

Searching for a term starts at the root and walks down the tree:
- in each node, a linear search over the small vector of keys finds the correct key or the child to follow
- eventually a leaf is reached where the key is either found or determined to be absent

## How the B-Tree Is Implemented Here

This project implements its own minimal B-Tree map, instead of using `std::collections::BTreeMap`, to keep the structure explicit and educational.  
Key points of the implementation:

- The degree `T` is fixed (`T = 2`), with a maximum of `2*T-1` keys per node.
- Each node stores:
  - a vector of keys
  - a vector of values (postings lists for terms)
  - a vector of children (for internal nodes)
  - a flag indicating whether it is a leaf
- Insertion uses the classic B-Tree algorithm:
  - if the root is full, it is split and a new root is created
  - insert_non_full recursively descends to the correct child
  - if a child is full during descent, it is split before continuing
- Lookup walks the tree from root to leaf, comparing the search key with the keys stored in each node.
- An in-order iterator is provided to traverse keys in sorted order, mainly for testing and introspection.

This implementation is intentionally minimal, does not support deletion, and is meant only for understanding the mechanics of B-Trees.

# How Searching Works in This Project

Searching follows these steps:

1. Tokenization of the query  
   - split text into tokens  
   - lowercase  
   - remove stopwords  
   - apply simple stemming  

2. B-Tree lookup  
   For each term, retrieve the postings list from the B-Tree.

3. Scoring  
   A simplified TF × IDF model:
   `TF` = frequency of term in document  
   `IDF = ln(doc_count / df), clamped to >= 0`
   `score += TF * IDF`

4. Results sorted by score  
5. Snippet generation based on stored byte offsets  

# How Full-Text Search Scoring Works (General Overview)

Real search engines use more advanced ranking models such as:

- TF-IDF  
- BM25  
- cosine similarity  
- neural embeddings  
- learning-to-rank  

This project intentionally uses a basic TF-IDF variant to keep the code easy to follow.

# How Scoring Is Implemented Here

```rust
idf = (doc_count / df).ln().max(0.0)
tf = posting.positions.len() as f32
score += tf * idf
```

This is intentionally simple and does not include:

- document length normalization  
- BM25 saturation  
- phrase scoring  
- multi-term heuristics  

# How to Use

Index documents:

```sh
cargo run -- index --db index.bin examples/the_odyssey.txt
cargo run -- index --db index.bin examples/othello.txt
```

Search:

```sh
cargo run -- search --db index.bin "query terms"
```

Run tests:

```sh
cargo test
```

# Disclaimer

This is a didactic Proof of Concept intended for learning and experimentation only.  
It is not intended as a real search engine implementation.
