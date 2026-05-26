use std::collections::HashMap;
pub mod similarity;
pub mod graph;
pub mod errors;
pub mod storage;
pub mod repl;

// use std::sync::{Arc,RwLock};

use graph::{ Graph };
use errors::VektaError;

use serde::{Serialize, Deserialize};


pub struct Engine {
    pub documents: HashMap<u64, Document>,
    pub next_id: u64,
    pub graph: Graph,
}

pub struct SearchResult <'a>{
    pub id:u64,
    pub score:f64,
    pub text:&'a str
}

impl Engine {
    pub fn new() -> Self {
        Engine { documents: HashMap::new(), next_id: 1, graph: Graph::new() }
    }
    pub fn add_document(&mut self, text: String, embedding: Vec<f64>) -> u64 {
        let id = self.next_id;
        let doc = Document::new(id, text, embedding);
        self.documents.insert(id, doc);
        self.next_id += 1;
        id
    }
    pub fn search<'a>(&'a self, query: &[f64], top_k: usize) -> Result<Vec<SearchResult<'a>>, VektaError> {
        if 
        self.documents.is_empty() {
            return Err(VektaError::IoError(String::from("database is empty")));
        }

        // check dimension mismatch against first document
        let first = self.documents.values().next().unwrap();
        if first.embedding.len() != query.len() {
            return Err(VektaError::DimensionMismatch {
                expected: first.embedding.len(),
                got: query.len(),
            });
        }

        let mut scores: Vec<SearchResult> = self.documents
            .iter()
            .map(|(id, doc)| {
                let score = similarity::cosine_similarity(query, &doc.embedding);
                // (*id, score,doc.text.as_str())
                SearchResult{
                    id:*id,
                    score:score,
                    text:doc.text.as_str()
                }
            })
            .collect();

        scores.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        scores.truncate(top_k);
        Ok(scores)
    }
    pub fn add_edge(
        &mut self,
        from: u64,
        to: u64,
        label: String,
        weight: f64
    ) -> Result<(), VektaError> {
        self.documents.get(&from).ok_or(VektaError::DocumentNotFound(from))?;
        self.documents.get(&to).ok_or(VektaError::DocumentNotFound(to))?;

        self.graph.add_edge(from, to, label, weight);
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize,Clone)]
pub struct Document {
    pub id: u64,
    pub text: String,
    pub embedding: Vec<f64>,
}

impl Document {
    pub fn new(id: u64, text: String, embedding: Vec<f64>) -> Self {
        Document { id, text, embedding }
    }
}


// pub type SharedEngine = Arc<RwLock<Engine>>;

// pub fn shared_engine(path: &str) -> Result<SharedEngine, VektaError> {
//     let engine = crate::engine::storage::load(path)?;
//     Ok(Arc::new(RwLock::new(engine)))
// }

// pub fn search_shared(
//     engine: &SharedEngine,
//     query: &[f64],
//     top_k: usize,
// ) -> Result<Vec<(u64, f64)>, VektaError> {
//     let db = engine.read().map_err(|_| VektaError::IoError(
//         String::from("lock poisoned")
//     ))?;
//     db.search(query, top_k)
// }