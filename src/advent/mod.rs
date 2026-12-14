pub mod day1;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod day6;
pub mod day7;
pub mod day8;
pub mod day9;

use std::ops::Add;

pub mod common {
    pub fn split_input_as_array(filepath: &str) -> Vec<String> {
        let input = std::fs::read_to_string(filepath).expect("Failed to read input file");
        input.lines().map(|line| line.to_string()).collect()
    }
    pub fn convert_to_int(input: &Vec<String>) -> Vec<i32> {
        input.iter().map(|s| s.parse::<i32>().unwrap()).collect()
    }
    pub fn read_to_string(filepath: &str) -> String {
        let input: String = std::fs::read_to_string(filepath).expect("Failed to read input file");
        input
    }
    pub fn get_char_indices(filepath: &str, match_char: char) -> (Vec<usize>, usize) {
        let input: String = std::fs::read_to_string(filepath).expect("Failed to read input file");
        let width = input.lines().count();
        let chars: Vec<char> = input.chars().filter(|c|!c.is_whitespace()).collect();
        let indices: Vec<usize> = chars.iter().enumerate().filter_map(|(i, c)| c.eq(&match_char).then_some(i)).collect();
        (indices, width)
    }
    pub fn convert_to_char_arr(input: &Vec<String>) -> Vec<char> {
        input.iter().flat_map(|s| s.chars()).collect()
    }
    
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Coordinate<T> {
    x: T,
    y: T,
}

impl<T> Coordinate<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl Add for Coordinate<usize> {
    type Output = Self;

    fn add (self, other: Self) -> Self::Output {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}
