use std::{collections::HashSet, hash::Hash};


#[derive(Debug)]
pub enum Ops {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

fn press_button(value: &usize, operation: &Ops) -> usize {
    match operation {
        Ops::Append(A) => {
            let mut exponent = 10;
            let mut res = *value;
            while A % exponent != *A {
                exponent *= 10;
            }
            
            (value * exponent) + A
        },
        Ops::Multiply(A) => value * A,
        Ops::Divide(A) => value / A,
        Ops::Replace(A, B) => {
            let value_str: String = format!("{value}");
            let modified = value_str.replace(&A.to_string(), &B.to_string());

            modified.parse().unwrap()
        },
        Ops::Oct => {
            let oct = format!("{value:o}");
            oct.parse().unwrap()
        },
        Ops::Bksp => value / 10,
    }
}

pub fn run(input: &Vec<String>, part: usize) -> usize {
    let parsed_input = remove_brackets(input);
    
    let operations = parse_operations(&parsed_input);
    let start_ops: Vec<&Ops> = operations.iter().filter(|ops| match ops { Ops::Append(n) => true, Ops::Replace(a, b) => true, _ => false }).collect();

    println!("Operations: {:?}", operations);

    let mut number_set: HashSet<usize> = HashSet::new();

    if part == 1 {
        let mut result = 0;

        for op1 in &start_ops { 
            for op2 in &operations {
                for op3 in &operations {
                    let mut result = 0;
                    result = press_button(&result, op1);
                    result = press_button(&result, op2);
                    result = press_button(&result, op3);
                    
                    number_set.insert(result);
                }
            }
        }
    }
    else {
        for op in start_ops {
            let mut result = 0;
            result = press_button(&result, &op);
            
            // Recursively expand & append operations
            get_operations(&result, &operations, &mut number_set);
        }    
    }
    number_set.iter().sum()
}

pub fn parse_operations(input: &Vec<String>) -> Vec<Ops> {
    let mut ops = Vec::with_capacity(input.len());

    let delimiters = ["*", "/", "->", "oct", "bksp", ""];

    for s in input {
        let prev_len = ops.len();
        
        for d in delimiters {
            let split: Vec<&str> = s.split(d).collect();
            
            if split.len() == 1 && d != "" {
                continue;
            }
            

            match d {
                "*" => ops.push(Ops::Multiply(split[1].parse().unwrap())),
                "/" => ops.push(Ops::Divide(split[1].parse().unwrap())),
                "->" => ops.push(Ops::Replace(split[0].parse().unwrap(), split[1].parse().unwrap())),
                "oct" => ops.push(Ops::Oct),
                "bksp" => ops.push(Ops::Bksp),
                _ => ops.push(Ops::Append(split[1].parse().unwrap())),
            }
            break;

        }
        
    }
    
    ops
}
fn remove_brackets (input: &Vec<String>) -> Vec<String>{
    let parsed_input: Vec<String> = input.iter().map(|s | s[1..s.len()-1].to_string()).collect();
    parsed_input
}

pub fn get_operations (value: &usize, operations: &Vec<Ops>, set: &mut HashSet<usize>) {
    let result = *value;

    for op in operations {
        let next_result = press_button(&result, &op);
        
        if set.contains(&next_result) || next_result > 9999 || next_result == 0 {
            continue;
        }
    
        set.insert(next_result);
        get_operations(&next_result, operations, set);
    }
}
