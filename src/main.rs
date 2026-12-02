pub mod advent;

use advent::common::{split_input_as_array, convert_to_int, read_to_string};
fn main() {
    // Day 1
    let input = read_to_string("src/input/day2.txt");

    let result: i32 = advent::daily::day2(input.as_str(), 2);
    println!("Result: {}", result);
}
fn day_1 () {
    let input: Vec<String> = split_input_as_array("src/input/day1.txt");
    let numeric_input: Vec<i32> = convert_to_int(&input);

    let result: i32 = advent::daily::day1(&numeric_input, 2);
}
fn day_2 () {
    let input = read_to_string("src/input/day2.txt");

    let result: i32 = advent::daily::day2(input.as_str(), 2);
    println!("Result: {}", result);
}