use indexmap::IndexMap;

pub fn run(input: &str, part: i32) -> usize {
    let mut distance_travelled: usize = 0;
   
    let color_mapping: IndexMap<char, usize> = 
        if part == 1 { 
            IndexMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6),]) 
        } 
        else {
            IndexMap::from([('r', 1), ('o', 6), ('y', 5), ('g', 4), ('b', 3), ('v', 2),]) 
        };
    
    let current_input = 
        if part == 1 { 
            input.to_string() 
        } 
        else {  //Rearrange the string to prioritize furthest distance
            // Part 2 could be optimized further by removing the string rearrangement and instead storing counts only.
            // I instead opted for the below implementation so I could reuse Part 1's distance travelled loop.
            let mut counts: Vec<usize> = vec![0, 0, 0, 0, 0, 0];
            for c in input.chars() {
                let count_index: usize = *color_mapping.get(&c).unwrap();
                counts[count_index - 1] += 1;
            }

            let mut rearranged_chars: Vec<String> = Vec::with_capacity(6);
            
            for c in color_mapping.keys() {
                rearranged_chars.push(c.to_string().repeat(counts[rearranged_chars.len()]))
            }

            let rearranged = rearranged_chars.join("");
            rearranged
        };

    for c in current_input.chars() {
        let current_position: usize = (distance_travelled % 6) + 1;

        let next_position: usize = *color_mapping.get(&c).unwrap();
        distance_travelled += if next_position > current_position { next_position - current_position } else { next_position + 6 - current_position };
    }
    
    // Copy template for each day
    distance_travelled
}