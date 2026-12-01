pub mod advent;

use advent::common::{split_input_as_array, convert_to_int};
fn main() {
    let input: Vec<String> = split_input_as_array("src/input/day1.txt");
    let numeric_input: Vec<i32> = convert_to_int(&input);

    let result: i32 = advent::daily::day1_p2(&numeric_input);
    println!("Result: {}", result);
}
