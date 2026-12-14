pub mod advent;
use std::time::Instant;
use advent::common::{split_input_as_array, convert_to_int, read_to_string};

use crate::advent::common::get_char_indices;
fn main() {
    //day_5();

    day_9();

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

    let result: i32 = advent::day3::run(&input, width, 1);
    println!("Result: {}", result);
}
fn day_4() {
    let input: Vec<String> = split_input_as_array("src/input/day4.txt");

    let start = Instant::now();
    let part1 = advent::day4::run(&input, 1);
    let elapsed = start.elapsed();

    let start2 = Instant::now();
    let part2: usize = advent::day4::run(&vec![input.join("")], 2);
    let elapsed2 = start2.elapsed();

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
    println!("\nPart 1 time taken: {:?}", elapsed);
    println!("Part 2 time taken: {:?}", elapsed2);
}
fn day_5() {
    let input: Vec<String> = read_to_string("src/input/day5.txt").split(" ").map(|s | s.to_string()).collect();

    let part1 = advent::day5::run(&input, 1);
    let part2 = advent::day5::run(&input, 2);
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
fn day_6() {
    let input: Vec<String> = split_input_as_array("src/input/day6.txt");
    let part1 = advent::day6::run(input, 1);
}
fn day_7() {
    let input: Vec<String> = split_input_as_array("src/input/day7.txt");
    let part1 = advent::day7::run(&input, 1);
}
fn day_8() {
    let input: Vec<String> = split_input_as_array("src/input/day8.txt");
    let part1 = advent::day8::run2(&input, 2);
}
fn day_9() {
    let input: Vec<String> = split_input_as_array("src/input/day9.txt");
    advent::day9::run(&input);
}