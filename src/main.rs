use std::path::Path;

use anyhow::Result;
use clap::{Parser, Subcommand};

use crate::{index::InvertedIndex, storage::Storage};
mod btree;
mod index;
mod search;
mod storage;
mod text;

#[derive(Parser, Debug)]
#[command(
    author = "Marco Cotrufo",
    version = "0.1.0",
    about = "Mini educational full-text search server in Rust"
)]
struct Cli {
    /// Path to the database file (binary)
    #[arg(short, long, default_value = "index.bin")]
    db: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Index a text file
    Index {
        /// Path to the .txt file to index
        file: String,
    },

    /// Search in the database
    Search {
        /// Query string
        query: String,

        /// Max results
        #[arg(short, long, default_value_t = 5)]
        limit: usize,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let mut index = if Path::new(&cli.db).exists() {
        Storage::load_index(&cli.db)?
    } else {
        InvertedIndex::default()
    };

    match cli.command {
        Commands::Index { file } => {
            let text = std::fs::read_to_string(&file)?;
            index.add_document(file.clone(), text);
            Storage::save_index(&cli.db, &index)?;
            println!("Indexed file: {}", file);
        }
        Commands::Search { query, limit } => {
            if index.docs.is_empty() {
                println!("Database is empty. Use `index` first.");
                return Ok(());
            }

            let results = index.search(&query, limit);
            if results.is_empty() {
                println!("No results for query: '{}'", query);
            } else {
                for (i, r) in results.iter().enumerate() {
                    println!("==============================");
                    println!("#{}  score: {:.4}", i + 1, r.score);
                    println!("File: {}", r.path);
                    println!("Snippet:\n{}\n", r.snippet);
                }
            }
        }
    }

    Ok(())
}
