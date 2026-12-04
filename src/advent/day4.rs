pub fn run(input: &Vec<String>, part: i32) -> usize {
    let mut instruction_count: usize = 0;

    for barcode in input {
        let first_idx = find_first_non_question(barcode);

        // No non-'?' found
        if first_idx == -1 {
            instruction_count += 1;
            continue;
        }
        
        let usize_idx = first_idx as usize;
        
        let wildcard_prefix = &barcode[0..usize_idx];
        let rest = &barcode[usize_idx..barcode.len()];

        let rebuilt_str: String = rest.to_owned() + wildcard_prefix;

        let mut slice_sz = 1;
        
        while slice_sz <= rebuilt_str.len() {
            let slice = &rebuilt_str[0..slice_sz];

            if repeats(slice, &rebuilt_str) {
                break;
            }

            slice_sz += 1;
        }

        instruction_count += slice_sz;

    }

    instruction_count
}

fn repeats(slice: &str, full: &String) -> bool {
    let mut slice_sz: usize = slice.len();
    let mut next_idx: usize = 0;

    let mut matching_slice: String = slice.to_string();
    while next_idx < full.len() {
        if next_idx + slice_sz > full.len () {
            slice_sz = full.len() - next_idx;
            matching_slice = matching_slice[0..slice_sz].to_string();
        }
        let this_slice: &str = &full[next_idx..next_idx+slice_sz];
        let res: Option<String> = coalesce(&matching_slice, this_slice);
        
        let matched_str: String = match res {
            Some(s) => s,
            None => return false,
        };
        next_idx += slice_sz;
        matching_slice = matched_str;
    }
    
    return true;
}
fn find_first_non_question (barcode: &String) -> i32 {
    let chars: Vec<char> = barcode.chars().collect();
    for i in 0..chars.len() {
        if chars[i] != '?' {
            return i as i32;
        }
    }
    return -1;
}
fn coalesce (slice1: &str, slice2: &str) -> Option<String> {
    let mut coalesced_vec: Vec<char> = vec!['?'; slice1.len()];
    let q_byte = '?' as u8;
    
    for i in 0..slice1.len() {
        let char1: u8 = slice1.as_bytes()[i];
        let char2: u8 = slice2.as_bytes()[i];

        if char1 == char2 {
            coalesced_vec[i] = char1 as char;
        }
        else if char1 == q_byte {
            coalesced_vec[i] = char2 as char;
        } else if char2 == q_byte {
            coalesced_vec[i] = char1 as char;
        }
        else {
            return None;
        }
    }

    let s: String = coalesced_vec.iter().collect();
    Some(s)
}