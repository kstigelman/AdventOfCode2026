use std::{collections::{HashMap, btree_map::Keys}, thread::current};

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

pub fn day2(input: &str, part: i32) -> i32 {
    let mut distance_travelled = 0;
   
    // A Haiku:
    // 'Part one is simple
    // Part two is much messier
    // If it works it works'
    // 
    // In retrospect, using a map to correlate color to index might have been cleaner
    let current_input = if part == 1 { input.to_string() } else {
        let mut counts = vec![0, 0, 0, 0, 0, 0];
        for c in input.chars() {
            let count_index = match c {
                'r' => 1,
                'o' => 6,
                'y' => 5,
                'g' => 4,
                'b' => 3,
                'v' => 2,
                _ => panic!("Character is not legal!"),
            };

            counts[count_index - 1] += 1;
        }

        let mut rearranged_chars: Vec<String> = Vec::with_capacity(6);
        
        rearranged_chars.push("r".repeat(counts[rearranged_chars.len()]));
        rearranged_chars.push("v".repeat(counts[rearranged_chars.len()]));
        rearranged_chars.push("b".repeat(counts[rearranged_chars.len()]));
        rearranged_chars.push("g".repeat(counts[rearranged_chars.len()]));
        rearranged_chars.push("y".repeat(counts[rearranged_chars.len()]));
        rearranged_chars.push("o".repeat(counts[rearranged_chars.len()]));


        let rearranged = rearranged_chars.join("");
        rearranged
    };
    for c in current_input.chars() {
        let current_position = (distance_travelled % 6) + 1;

        let next_position = match c {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            _ => panic!("Character is not legal!"),
        };
        distance_travelled += if next_position > current_position { next_position - current_position } else { next_position + 6 - current_position };

    }
    
    // Copy template for each day
    distance_travelled
}