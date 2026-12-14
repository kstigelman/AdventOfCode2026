use std::{collections::{HashMap, HashSet}, fmt};
use crate::advent::Coordinate;

/*
#[derive(Debug, Clone, Copy)]
struct Coordinate {
    x: i32,
    y: i32,
}*/
#[derive(Debug, Clone)]
struct Node {
    id: String,
    location: Option<Coordinate<i32>>,
}



pub fn run(input: &Vec<String>, part: usize) {
    let map: HashMap<String, Vec<String>> = split_instruction(input);

    
    let mut node_stack: Vec<Node> = Vec::new();
    
    node_stack.push(Node {
        id: String::from("SHOVEL"),
        location: None,
    });

    let mut i: usize = 0;

    // Expand node stack
    while i < node_stack.len() {
        let current_node: &Node = &node_stack[i];
        let id: String = current_node.id.clone();
        
        let next_instruction: Option<&Vec<String>> = map.get(&id);

        let parsed: &Vec<String> = next_instruction.unwrap();

        if parsed.contains(&String::from("from")) {
            //let translation = parse_coordinate(&parsed[2]).unwrap();
            let from = parse_coordinate(&parsed[4]);

            if from.is_none() {
                push_or_fill(&mut node_stack, Node { id: parsed[4].clone(), location: None });
            }
        }
        else if parsed.contains(&String::from("at")) {
            push_or_fill(&mut node_stack, Node { 
                id: parsed[0].clone(), 
                location: parse_coordinate(&parsed[3])
            });
        }
        else if parsed.contains(&String::from("between")) {

            let loc1 = parse_coordinate(&parsed[3]);
            let loc2 = parse_coordinate(&parsed[5]);

            
            if loc1.is_none() {
                push_or_fill(&mut node_stack, Node { 
                    id: parsed[3].clone(), 
                    location: None,
                });
            }
            if loc2.is_none() {
                push_or_fill(&mut node_stack, Node { 
                    id: parsed[5].clone(), 
                    location: None,
                });
            }
        }
        i += 1;
        
    }
    
    let mut sorted_stack: Vec<Node> = Vec::new();
    let mut insert_split = 0;

    for n in &node_stack {
        if !n.location.is_none() {
            sorted_stack.push(n.clone());
        }
        else {
            sorted_stack.insert(insert_split, n.clone());
            insert_split += 1;
        }
    }

    let mut final_stack: Vec<Node> = Vec::new();
    
    // Resolve dependencies
    for mut i in 0..sorted_stack.len() {
        
        let node: &Node = &sorted_stack[sorted_stack.len() - 1 - i];

    //for node in sorted_stack.iter().rev() {
        if !node.location.is_none() {
            final_stack.push(node.clone());
            continue;
        }
        let id = node.id.clone();

        let values = map.get(&id).unwrap();

        if values.contains(&String::from("from")) {
            let offset = parse_coordinate(&values[2]).unwrap();
            let other_node_option = get_node_with_id(&node_stack, values[4].clone());
            let other_node = other_node_option.unwrap();

            let other_location = other_node.location;
            
            if other_location.is_none() {
                continue;
            }
            let res_location = add(offset, other_location.clone().unwrap());
            push_or_fill(&mut node_stack, Node{ id: id, location: Some(res_location), });
        }
        else if values.contains(&String::from("between")) {
            let loc1 = &values[3];
            let loc2 = &values[5];

            let mut final_position: Coordinate<i32>;

            if is_identifier(loc1) {
                let id1_node: &Node = get_node_with_id(&node_stack, loc1.clone()).unwrap();
                
                if is_identifier(loc2) {
                    let id2_node: &Node = get_node_with_id(&node_stack, loc2.clone()).unwrap();
                    if id1_node.location.is_none() || id2_node.location.is_none() {
                        continue;
                    }
                    final_position = find_midpoint(id1_node.location.unwrap(), id2_node.location.unwrap());
                }
                else {
                    if id1_node.location.is_none() {
                        continue;
                    }
                    final_position = find_midpoint(id1_node.location.unwrap(), parse_coordinate(loc2).unwrap());
                }
            } else if is_identifier(loc2) {
                let id2_node: &Node = get_node_with_id(&node_stack, loc2.clone()).unwrap();
                if id2_node.location.is_none() {
                    continue;
                }
                final_position = find_midpoint(parse_coordinate(loc1).unwrap(), id2_node.location.unwrap());
            } else {
                final_position = find_midpoint(parse_coordinate(loc1).unwrap(), parse_coordinate(loc2).unwrap());
            }
            
            
            push_or_fill(&mut node_stack, Node{ id: id, location: Some(final_position)});
        }

        if i == sorted_stack.len() - 1 && node.location.is_none() {
            i = 0;
        }
        
        
        // Calculate location
    }
    
    println!("Part 1: {:?}", get_node_with_id(&node_stack, String::from("SHOVEL")).unwrap());

    
    
}

fn find_midpoint (loc1: Coordinate<i32>, loc2: Coordinate<i32>) -> Coordinate<i32> {
    Coordinate{
        x: (loc2.x + loc1.x) / 2,
        y: (loc2.y + loc1.y) / 2,
    }
}
fn add (loc1: Coordinate<i32>, loc2: Coordinate<i32>) -> Coordinate<i32> {
    Coordinate { 
        x: loc1.x + loc2.x, 
        y: loc1.y + loc2.y,
    }
}
fn get_node_with_id (stack: &Vec<Node>, identifier: String) -> Option<&Node> {
    stack.iter().find(|n| n.id == identifier)
}
fn push_or_fill (stack: &mut Vec<Node>, node: Node) {
    let idx: Option<usize> = stack.iter().position(|n| n.id == node.id);

    if idx.is_none() {
        
        stack.push(node);

    }
    else {
        let unwrapped_idx = idx.unwrap();
        
        if stack[unwrapped_idx].location.is_none() {
            stack[unwrapped_idx].location = node.location
        }
    }
    
}
pub fn expand(key: String, map: &HashMap<String, Vec<String>>) {
    let next = map.get(&key).unwrap();

    if next.contains(&String::from("from")) {
        
    }
    else if next.contains(&String::from("at")) {
        
    }
    else if next.contains(&String::from("between")) {
        
    }
}
pub fn split_instruction(input: &Vec<String>) -> HashMap<String, Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
  
    for line in input {
        let instructions: Vec<String> = line.split(" ").map(|s| s.to_string()).collect();
        let id = instructions[0].clone();
        map.insert(id, instructions);
    }
    map
}
pub fn get_all_references_ids (input: &Vec<String>) -> HashSet<String> {
    let mut set: HashSet<String> = HashSet::new();

    for line in input {
        set.extend(line.split(" ").filter(|s| *s != "is" && *s != "from" && *s != "at" && *s != "between" && !s.to_string().contains("")).map(|s|s.to_string()));
    }
    set
}
fn is_identifier(value: &str) -> bool {
    parse_coordinate(value).is_none()
}
fn parse_coordinate(coord_str: &str) -> Option<Coordinate<i32>> {
    let pair: Vec<&str> = coord_str.split(",").collect();
    
    if pair.len() == 1 {
        return None
    }
    Some(Coordinate{
        x: pair[0].parse().unwrap(),
        y: pair[1].parse().unwrap(),
    })
}
pub fn is_coordinate(test_str: String) -> bool {
    test_str.contains(',')
}