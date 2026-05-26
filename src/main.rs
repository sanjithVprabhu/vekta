mod engine;

// use engine::Document;
use engine::Engine;
use anyhow::Error;
// use engine::storage::{ load, save };
// use engine::{ search_shared, shared_engine };
// use std::thread;
// use std::sync::Arc;

fn main() -> Result<(), Error> {
    println!("Vekta Starting...");
    println!("type 'help' for commands or 'quit' to exit\n");

    let save_path = "vekta.json";
    let mut db = engine::storage::load(save_path)
        .unwrap_or_else(|_| Engine::new());

    println!("loaded {} documents", db.documents.len());

    // seed with data if empty
    if db.documents.is_empty() {
        let id1 = db.add_document(
            String::from("the quick brown fox"),
            vec![0.9, 0.1, 0.0],
        );
        let id2 = db.add_document(
            String::from("a lazy dog sleeping"),
            vec![0.1, 0.9, 0.0],
        );
        let id3 = db.add_document(
            String::from("fast fox running wild"),
            vec![0.8, 0.2, 0.0],
        );
        let id4 = db.add_document(
            String::from("dog chasing fox"),
            vec![0.5, 0.5, 0.0],
        );
        db.add_edge(id1, id2, String::from("RELATED_TO"), 0.8)?;
        db.add_edge(id1, id3, String::from("SIMILAR"), 0.9)?;
        db.add_edge(id2, id4, String::from("RELATED_TO"), 0.7)?;
        db.add_edge(id3, id4, String::from("SIMILAR"), 0.6)?;
        engine::storage::save(&db, save_path)?;
        println!("seeded with 4 documents\n");
    }

    engine::repl::run(&mut db, save_path);

    Ok(())
}