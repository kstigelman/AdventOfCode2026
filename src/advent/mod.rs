pub mod daily;

pub mod common {
    pub fn split_input_as_array(filepath: &str) -> Vec<String> {
        let input = std::fs::read_to_string(filepath).expect("Failed to read input file");
        input.lines().map(|line| line.to_string()).collect()
    }
    pub fn convert_to_int(input: &Vec<String>) -> Vec<i32> {
        input.iter().map(|s| s.parse::<i32>().unwrap()).collect()
    }
    pub fn read_to_string(filepath: &str) -> String {
        let input = std::fs::read_to_string(filepath).expect("Failed to read input file");
        input
    }
}

