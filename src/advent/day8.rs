use std::fs::read;



pub fn run(input: &Vec<String>) {
    let seed: &str = input[0].split(": ").nth(1).unwrap();
    let start: usize = input[1].split(": ").nth(1).unwrap().parse().unwrap();
    let length: usize = input[2].split(": ").nth(1).unwrap().parse().unwrap();
    

    let mut large_str = String::from(seed);

    let mut section: usize = 1;
    let mut str_len: usize = 0;

    let mut current = 0;

    while str_len < length + start {
        let curr_slice = &large_str[section-1..section+section-1].to_string();

        let reverse_str: String = curr_slice.chars().rev().collect();
        large_str += &reverse_str;

        str_len = large_str.len();
        current += section;
        section += 1;
        
        println!("{}", large_str);
    }
    println!("Result: {}", &large_str[start-1..start+length-1]);
}

pub fn run2(input: &Vec<String>, part: usize) {
    
    let seed: &str = input[0].split(": ").nth(1).unwrap();
    let mut start: usize = input[1].split(": ").nth(1).unwrap().parse().unwrap();
    let length: usize = input[2].split(": ").nth(1).unwrap().parse().unwrap();
    
    if part == 2 {
        start += 100000000000000;
    }

    let mut read_slice = String::from(seed);

    let mut section: usize = 1;
    let mut str_len: usize = 0;

    let mut current_slice_start = 0;
    let mut current = 0;

    while current < start + length {
        if section % 1000 == 0 {
            println!("Slice: {}, Full: {}", section, current);
            
        }
        let next_slice = &read_slice[0..section].to_string();
        
        let reverse_str: String = next_slice.chars().rev().collect();
        
        let full_slice = read_slice.clone() + &reverse_str;
        
        
        //str_len = read_slice.len();
        
        read_slice = full_slice[1..full_slice.len()].to_string();
        
        section += 1;
        current += reverse_str.len();
    }
    println!("Result: {}", &read_slice[start-section..start-section+length]);
}