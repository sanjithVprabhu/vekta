use std::fs;
use std::path::Path;
use serde::{Serialize, Deserialize};
use crate::engine::errors::VektaError;
use crate::engine::{Engine, Document};
// use crate::engine::graph::{Graph, Edge};

#[derive(Serialize, Deserialize)]
pub struct VektaSnapshot {
    pub documents: Vec<Document>,
    pub edges: Vec<(u64, u64, String, f64)>,
}

pub fn save(engine: &Engine, path: &str) -> Result<(), VektaError> {
    let mut edges: Vec<(u64, u64, String, f64)> = Vec::new();
    
    for (from, edge_list) in &engine.graph.adjacency {
        for edge in edge_list {
            edges.push((*from, edge.to, edge.label.clone(), edge.weight));
        }
    }

    let snapshot = VektaSnapshot {
        documents: engine.documents.values().cloned().collect(),
        edges,
    };

    let json = serde_json::to_string_pretty(&snapshot)
        .map_err(|e| VektaError::IoError(e.to_string()))?;
    
    fs::write(path, json)
        .map_err(|e| VektaError::IoError(e.to_string()))?;
    
    Ok(())
}

pub fn load(path: &str) -> Result<Engine, VektaError> {
    if !Path::new(path).exists() {
        return Ok(Engine::new());
    }

    let json = fs::read_to_string(path)
        .map_err(|e| VektaError::IoError(e.to_string()))?;

    let snapshot: VektaSnapshot = serde_json::from_str(&json)
        .map_err(|e| VektaError::IoError(e.to_string()))?;

    let mut engine = Engine::new();

    for doc in snapshot.documents {
        let id = doc.id;
        engine.documents.insert(id, doc);
        if id >= engine.next_id {
            engine.next_id = id + 1;
        }
    }

    for (from, to, label, weight) in snapshot.edges {
        engine.graph.add_edge(from, to, label, weight);
    }

    Ok(engine)
}