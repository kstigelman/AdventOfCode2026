use std::collections::HashMap;
use std::collections::HashSet;
use petgraph::graph::UnGraph;
use petgraph::prelude::*;
use nalgebra::Vector3;

pub fn run (input: Vec<String>, part: usize) {
    let connections: HashMap<u32, HashSet<u32>> = input.iter().map(|s: &String| {
        let split: Vec<&str> = s.split("-").collect();
        
        let id: u32 = split[0].parse().unwrap();
        let conn_list: HashSet<u32> = split[1].split(",").map(|s| s.parse().unwrap()).collect();
        (id, conn_list)
    }).collect();

    let mut nodes: Vec<(u32, u32)> = Vec::new();
    
    for (key, value_set) in connections {
        for v in value_set {
            nodes.push((key, v));
        }
    }

    let graph: Graph<i32, (), petgraph::prelude::Undirected> = UnGraph::<i32, ()>::from_edges(&nodes);

    let mut consumed_nodes: Vec<NodeIndex> = Vec::new();

    let corner = find_first_corner(&graph);
    consumed_nodes.push(corner.unwrap());

    let mut current: Option<NodeIndex> = corner;
    let mut sorted: Vec<NodeIndex> = Vec::new();

    while current != None {
        consumed_nodes.push(current.unwrap());
        sorted.push(current.unwrap());
        current = find_node_with_least_neighbors(&graph, current.unwrap(), &consumed_nodes);
    }

    println!("Middle: {}", sorted[sorted.len()/2].index());
  
}

fn find_first_corner (graph: &Graph<i32, (), Undirected>) -> Option<NodeIndex> {
    for idx in graph.node_indices() {
        if graph.neighbors(idx).count() == 2 {
            return Some(idx)
        }
    }
    None
}
fn find_node_with_least_neighbors (graph: &Graph<i32, (), Undirected>, idx: NodeIndex, consumed_nodes: &Vec<NodeIndex>) -> Option<NodeIndex> {
    let mut least: Option<NodeIndex> = None;
    let mut least_count = 4;

    for neighbor in graph.neighbors(idx) {
        if consumed_nodes.contains(&neighbor) {
            continue;
        }
        let next_neighbor_count = graph.neighbors(neighbor).count();
        let weight: usize = get_weight (graph, neighbor, consumed_nodes);
        
        if least == None {
            least_count = weight;
            least = Some(neighbor);
        }
        else if weight == least_count && next_neighbor_count > graph.neighbors(least.unwrap()).count() {
                least_count = weight;
                least = Some(neighbor); 
        }
        else if weight < least_count {
                least_count = weight;
                least = Some(neighbor);  
        }
        
    }

    least
}
fn get_weight (graph: &Graph<i32, (), Undirected>, idx: NodeIndex, consumed_nodes: &Vec<NodeIndex>) -> usize {
    let nonvisited: Vec<NodeIndex> = graph.neighbors(idx).filter(|idx| !consumed_nodes.contains(idx)).collect();
    nonvisited.len() 
}

//TODO: Functions for part 2

fn flip_x (sorted_list: &Vec<NodeIndex>) {
    
}
fn flip_y () {

}
fn rotate_90() {

}