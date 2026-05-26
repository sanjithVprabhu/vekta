
use std::collections::HashMap;
use std::collections::VecDeque;
use std::collections::HashSet;

use serde::{Serialize, Deserialize};


#[derive(Debug, Serialize, Deserialize)]
pub struct Edge{
    pub to:u64,
    pub weight:f64,
    pub label:String
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Graph{
  pub adjacency: HashMap<u64,Vec<Edge>>,
}


impl Graph{
    pub fn new() ->Self{
        Graph{
            adjacency:HashMap::new()
        }
    }
    pub fn add_edge(&mut self,from:u64,to:u64,label:String,weight:f64)-> (){
        let new_edge = Edge{
            to,
            weight,
            label
        };
        self.adjacency.entry(from).or_insert_with(Vec::new).push(new_edge);
        
    }
    pub fn get_neighbors(&self,from:u64)->Option<&[Edge]>{
        self.adjacency.get(&from).map(|v| v.as_slice())

    }

    pub fn bfs(&self,start:u64) -> Vec<u64>{
        let mut visited:HashSet<u64> = HashSet::new();
        let mut queue:VecDeque<u64> = VecDeque::new();
        let mut result:Vec<u64> = Vec::new();

        visited.insert(start);

        queue.push_back(start);

        while let Some(current) = queue.pop_front(){
            result.push(current);

        if let Some(neighbors) = self.adjacency.get(&current){
            for edge in neighbors{
                if !visited.contains(&edge.to){
                    visited.insert(edge.to);
                    queue.push_back(edge.to);
                }
            }
        }
        }
        result


    }
    #[allow(dead_code)]
    pub fn dfs(&self,start:u64) -> Vec<u64>{
        let mut visited:HashSet<u64> = HashSet::new();
        let mut stack:Vec<u64> = Vec::new();
        let mut result:Vec<u64> = Vec::new();

        visited.insert(start);

        stack.push(start);

        while let Some(current) = stack.pop(){
            result.push(current);

        if let Some(neighbors) = self.adjacency.get(&current){
            for edge in neighbors{
                if !visited.contains(&edge.to){
                    visited.insert(edge.to);
                    stack.push(edge.to);
                }
            }
        }
        }
        result


    }
}



