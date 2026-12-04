pub mod advent;

use advent::common::{split_input_as_array, convert_to_int, read_to_string};

use crate::advent::common::get_char_indices;
fn main() {
    // Day 1
    day_3();
}
fn day_1 () {
    let input: Vec<String> = split_input_as_array("src/input/day1.txt");
    let numeric_input: Vec<i32> = convert_to_int(&input);

    let result: i32 = advent::day1::run(&numeric_input, 2);
    println!("Result: {}", result);
}
fn day_2 () {
    let input = read_to_string("src/input/day2.txt");

    let result:  usize = advent::day2::run(input.as_str(), 2);
    println!("Result: {}", result);
}
fn day_3 () {
    let (input, width) = get_char_indices("src/input/day3.txt", '#');

    let result: i32 = advent::day3::run_pt2(&input, width, 1);
    println!("Result: {}", result);
}