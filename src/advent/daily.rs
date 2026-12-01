use std::collections::{HashMap, btree_map::Keys};

pub fn day_template(input: Vec<i32>) -> i32 {
        // Your solution here
        0
}

pub fn day1_p1(input: &Vec<i32>) -> i32 {
    let mut map: HashMap<i32, i32> = HashMap::with_capacity(input.len());

    for i in input {
        if map.contains_key(i) {
            map.insert(*i, map.get(i).unwrap() + 1);
        } else {
            map.insert(*i, 1);
        }
    }
    
    let mut sorted: Vec<_> = map.iter().collect();

    
    sorted.sort_by_key(|entry: &(&i32, &i32)| entry.1);

    

    let slice = sorted[sorted.len() - 3..].to_vec();

    slice.iter().map(|entry| entry.0).product()
}
pub fn day1_p2(input: &Vec<i32>) -> i32 {
    let mut map: HashMap<i32, i32> = HashMap::with_capacity(input.len());

    for i in input {
        if map.contains_key(i) {
            map.insert(*i, map.get(i).unwrap() + 1);
        } else {
            map.insert(*i, 1);
        }
    }
    
    let mut sorted: Vec<_> = map.iter().collect();

    
    sorted.sort_by_key(|entry: &(&i32, &i32)| entry.1);

    
    
    let slice = sorted[..3].to_vec();
    println!("Slice: {:?}", slice);
    slice.iter().map(|entry| entry.0).product()
}