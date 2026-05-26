use std::io::{ self,Write, BufRead };
use crate::engine::Engine;
use crate::engine::errors::VektaError;
use crate::engine::storage;

pub fn run(engine: &mut Engine, save_path: &str) {
    let stdin = io::stdin();
    // let stdout = io::stdout();

    loop {
        // print prompt
        print!("vekta> ");
        io::stdout().flush().unwrap();

        // read line
        let mut line = String::new();
        stdin.lock().read_line(&mut line).unwrap();
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        // parse and execute
        match handle_command(engine, line, save_path) {
            Ok(should_quit) => {
                if should_quit {
                    println!("goodbye");
                    break;
                }
            }
            Err(e) => println!("error: {}", e),
        }
    }
}

fn handle_command(engine: &mut Engine, line: &str, save_path: &str) -> Result<bool, VektaError> {
    let mut parts = line.split_whitespace();
    let command = parts.next().unwrap_or("");

    match command {
        "quit" | "exit" => Ok(true),

        "save" => {
            storage::save(engine, save_path)?;
            println!("saved to {}", save_path);
            Ok(false)
        }

        "list" => {
            if engine.documents.is_empty() {
                println!("no documents");
            } else {
                for (id, doc) in &engine.documents {
                    println!("  {} | {}", id, doc.text);
                }
            }
            Ok(false)
        }

        "search" => handle_search(engine, &mut parts),

        "add" => handle_add(engine, &mut parts),

        "neighbors" => handle_neighbors(engine, &mut parts),

        "bfs" => handle_bfs(engine, &mut parts),
        "edge" => handle_edge(engine,&mut parts),
        "help" => {
            println!("commands:");
            println!("  search <f64> <f64> ... top <n>  — vector similarity search");
            println!("  add \"text\" <f64> <f64> ...      — add a document");
            println!("  neighbors <id>                  — get graph neighbors");
            println!("  bfs <id>                        — breadth first traversal");
            println!("  list                            — list all documents");
            println!("  save                            — save to disk");
            println!("  quit                            — exit vekta");
            Ok(false)
        },

        _ => {
            println!("unknown command: {}. try: search, add, neighbors, bfs, list, save, quit", command);
            Ok(false)
        },
        

    }
}

fn handle_search(
    engine: &mut Engine,
    parts: &mut dyn Iterator<Item = &str>
) -> Result<bool, VektaError> {
    let mut embedding: Vec<f64> = Vec::new();
    let mut top_k = 3;

    let tokens: Vec<&str> = parts.collect();

    let mut i = 0;
    while i < tokens.len() {
        if tokens[i] == "top" {
            if let Some(k) = tokens.get(i + 1) {
                top_k = k.parse::<usize>().unwrap_or(3);
                i += 2;
                continue;
            }
        }
        if let Ok(n) = tokens[i].parse::<f64>() {
            embedding.push(n);
        }
        i += 1;
    }

    if embedding.is_empty() {
        println!("usage: search <f64> <f64> ... top <n>");
        return Ok(false);
    }

    let results = engine.search(&embedding, top_k)?;
    for search_result in &results {
        let doc = engine.documents.get(&search_result.id).unwrap();
        println!("  score: {:.4} | {}", search_result.score, search_result.text);
    }
    Ok(false)
}

fn handle_add(
    engine: &mut Engine,
    parts: &mut dyn Iterator<Item = &str>
) -> Result<bool, VektaError> {
    let tokens: Vec<&str> = parts.collect();

    if tokens.is_empty() {
        println!("usage: add \"text\" <f64> <f64> ...");
        return Ok(false);
    }

    let text = tokens[0].trim_matches('"').to_string();

    let embedding: Vec<f64> = tokens[1..]
        .iter()
        .filter_map(|t| t.parse::<f64>().ok())
        .collect();

    if embedding.is_empty() {
        println!("need at least one embedding value");
        return Ok(false);
    }

    let id = engine.add_document(text, embedding);
    println!("added document with id: {}", id);
    Ok(false)
}

fn handle_edge(engine:&mut Engine, parts:&mut dyn Iterator<Item=&str>) -> Result<bool,VektaError>{
     let tokens:Vec<&str> = parts.collect();
     if tokens.is_empty(){
        println!("usage:add \"from\" \"to\"  \"relationship\" \"weight\"");
        return Ok(false);
     }
     if tokens.len() < 4 {
        println!("usage: edge <from> <to> <label> <weight>");
        return Ok(false);
    }

     let from:u64 = match tokens[0].parse()
     {
        Ok(f) => f,
        _ => {
            println!("Something went wrong while extracting from id");
            return Ok(false);
        } 
     };

     let to:u64 = match tokens[1].parse()
     {
        Ok(f) => f,
        _ => {
            println!("Something went wrong while extracting to id");
            return Ok(false);
        } 
     };
     let label = tokens[2].trim().to_string();
     let weight:f64 = match tokens[3].parse::<f64>()
     {
        Ok(f) => f,
        _ => {
            println!("Something went wrong while extracting weights");
            return Ok(false);
        } 
     };


                                               
     engine.add_edge(from, to, label.clone(), weight)?;
     println!("edge added: {} --[{}]--> {} (weight: {:.2})", from, label, to, weight);
     Ok(false)

}

fn handle_neighbors(
    engine: &mut Engine,
    parts: &mut dyn Iterator<Item = &str>
) -> Result<bool, VektaError> {
    let id: u64 = match parts.next() {
        Some(s) => s.parse().unwrap_or(0),
        None => {
            println!("usage: neighbors <id>");
            return Ok(false);
        }
    };

    match engine.graph.get_neighbors(id) {
        Some(edges) => {
            for edge in edges {
                println!("  {} | {} | weight: {:.2}", edge.to, edge.label, edge.weight);
            }
        }
        None => println!("no neighbors found for id {}", id),
    }
    Ok(false)
}

fn handle_bfs(
    engine: &mut Engine,
    parts: &mut dyn Iterator<Item = &str>
) -> Result<bool, VektaError> {
    let id: u64 = match parts.next() {
        Some(s) => s.parse().unwrap_or(0),
        None => {
            println!("usage: bfs <id>");
            return Ok(false);
        }
    };

    let order = engine.graph.bfs(id);
    for node_id in &order {
        if let Some(doc) = engine.documents.get(node_id) {
            println!("  {} | {}", node_id, doc.text);
        }
    }
    Ok(false)
}
