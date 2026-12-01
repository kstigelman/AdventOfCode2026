use std::collections::{HashMap, btree_map::Keys};

pub fn day_template(input: Vec<i32>, part: i32) -> i32 {
        // Copy template for each day
        0
}

pub fn day1(input: &Vec<i32>, part: i32) -> i32 {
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

    let slice: Vec<(&i32, &i32)> = if part == 1 { sorted[sorted.len() - 3..].to_vec() } else { sorted[..3].to_vec() };

    slice.iter().map(|entry| entry.0).product()
}
