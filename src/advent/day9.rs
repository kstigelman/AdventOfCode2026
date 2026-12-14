use crate::advent::{common::convert_to_char_arr, *};

static WIDTH: usize = 0;

pub fn run(input: &Vec<String>) {
    let char_arr: Vec<char> = convert_to_char_arr(input);
    let mut board = Board::new(char_arr);
    
    let width = board.width;

    resolve_coordinate(&mut board);


    for i in 0..board.tiles.len() {
        let tile = board.get_tile_by_index(i).unwrap();
        if tile.value == '.' {
            let new_value = tile.determine_value(&board);
            if new_value.is_none() {
                continue;
            }
            board.set_tile(tile.position, new_value.unwrap());
        }
    }
    for i in 0..board.tiles.len() {
        let tile = board.get_tile_by_index(board.tiles.len()-1-i).unwrap();
        if tile.value == '.' {
            let new_value = tile.determine_value(&board);
            if new_value.is_none() {
                continue;
            }
            board.set_tile(tile.position, new_value.unwrap());
        }
    }
    

    println!("Final board:");
    board.draw();

    println!("Print time: {}", board.get_print_time())
}

#[derive(PartialEq, Copy, Clone, Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}
#[derive(Copy, Clone, Debug)]
struct Trace {
    value: char,
    position: Coordinate<usize>,
}
impl Trace {
    fn get_print_time(&self, board: &Board) -> usize {
        let index = board.to_index(self.position);
        let distance_to_top_edge = index / board.width;
        let distance_to_left_edge = index % board.width;

        let base_print_time = match self.value {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => return 0,
        };

        base_print_time * (1 + distance_to_top_edge + (1000 * distance_to_left_edge))
       
    }
    fn get_connections(&self) -> Vec<Direction> {
        match self.value {
            '|' => vec![Direction::Up, Direction::Down],
            '-' => vec![Direction::Left, Direction::Right],
            'F' => vec![Direction::Down, Direction::Right],
            '7' => vec![Direction::Down, Direction::Left],
            'L' => vec![Direction::Up, Direction::Right],
            'J' => vec![Direction::Up, Direction::Left],
            '.' => vec![Direction::Up, Direction::Down, Direction::Left, Direction::Right],
            _ => vec![],
        }
    }
    fn get_valid_directions (&self, board: &Board) -> Vec<Direction> {
        let mut values: Vec<Direction> = Vec::new();

        let directions = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

        directions.iter().for_each(|dir| {
            let tile = board.get_tile_in_direction(self.position, *dir);

            
            if !tile.is_none() {
                let tile = tile.unwrap();
                if tile.get_connections().contains(&dir.opposite()) {
                    values.push(*dir);
                }
            }
        });
        
        values
    }
    fn match_direction_pair (&self, dir1: Direction, dir2: Direction) -> Option<char> {
        match (dir1, dir2) {
            (Direction::Up, Direction::Down) => Some('|'),
            (Direction::Left, Direction::Right) => Some('-'),
            (Direction::Up, Direction::Right) => Some('L'),
            (Direction::Up, Direction::Left) => Some('J'),
            (Direction::Down, Direction::Right) => Some('F'),
            (Direction::Down, Direction::Left) => Some('7'),
            _ => None,
        }
    }
    fn determine_value (&self, board: &Board) -> Option<char> {
        let directions = self.get_valid_directions(board);

        if directions.len() < 2 {
          None
        }
        else if directions.len() == 2{
            self.match_direction_pair (directions[0], directions[1])
        }
        else {
            let surrounding_tiles: [char; 4] = board.get_surrounding_values(self.position);

            let mut non_empty_directions: Vec<Direction> = Vec::new();
            let directions = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];


            for i in 0..surrounding_tiles.len() {
                let tile = surrounding_tiles[i];

                if tile != '#' && tile != '.' {
                    non_empty_directions.push(directions[i]);
                    
                }
            }
            if non_empty_directions.len() == 2 {
                if self.get_valid_directions(board).contains(&non_empty_directions[0]) && self.get_valid_directions(board).contains(&non_empty_directions[1]) {
                    return self.match_direction_pair(non_empty_directions[0], non_empty_directions[1]);
                }
            }
            else {
                
            }
            
            None
            

        }
    }
}
struct Board {
    tiles: Vec<Trace>,
    width: usize,
}

fn resolve_coordinate(board: &mut Board) {
    board.set_tile_at_index(0, 'F');
    board.set_tile_at_index(board.width - 1, '7');
    board.set_tile_at_index(board.width * (board.width - 1), 'L');
    board.set_tile_at_index((board.width * board.width) - 1, 'J');

    
    let obstructed: Vec<Trace> = board.get_tiles_of_value('#');

    let directions = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

    for trace in obstructed {
        for direction in directions {
            let tile: Option<Trace> = board.get_tile_in_direction(trace.position, direction);

            if let Some(piece) = tile {
                if piece.value == '.' {
                    let mut new_piece = piece;
                    let new_value = new_piece.determine_value(board);
                    if new_value.is_none() {
                        continue;
                    }
                
                    board.set_tile(new_piece.position, new_value.unwrap());
                }
            }
        }
    }
}
impl Board {
    fn new(tiles: Vec<char>) -> Board {
        let width = (tiles.len() as f64).sqrt() as usize;
        let mut board_tiles: Vec<Trace> = Vec::new();
        for i in 0..tiles.len() {
            let coord = Coordinate::new(i % width, i / width);
            board_tiles.push(Trace { value: tiles[i], position: coord });
        }
        Board { tiles: board_tiles, width }
    }
    fn set_tile(&mut self, coord: Coordinate<usize>, value: char) {
        let idx = self.to_index(coord);
        if idx < 0 || idx >= self.tiles.len() {
            return;
        }
        self.tiles[idx].value = value;
        
    }
    fn set_tile_at_index(&mut self, idx: usize, value: char) {
        if idx < 0 || idx >= self.tiles.len() {
            return;
        }
        self.tiles[idx].value = value;
        
    }
    fn get_tiles_of_value(&self, value: char) -> Vec<Trace> {
        self.tiles.iter().filter(|tile| tile.value == value).cloned().collect()
    }
    fn get_tile_by_index(&self, idx: usize) -> Option<Trace> {
        if idx > self.tiles.len() {
            return None;
        }
        self.tiles.get(idx).copied()
    }
    fn get_tile_by_coordinates(&self, coord: Coordinate<usize>) -> Option<Trace> {
        if coord.x >= self.width || coord.y >= self.width {
            return None;
        }
        
        self.tiles.get(self.to_index(coord)).copied()
    }
    fn get_surrounding_values(&self, coord: Coordinate<usize>) -> [char; 4] {
        let mut tiles = ['#'; 4];
        let directions = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

        let mut i = 0;
        for direction in directions {
            let tile = self.get_tile_in_direction(coord, direction);
            if !tile.is_none() {
                tiles[i] = tile.unwrap().value;
            }
            else {
                tiles[i] = '#';
            }
            i += 1;
        }
        tiles
    }
    fn get_tile_in_direction(&self, coord: Coordinate<usize>, direction: Direction) -> Option<Trace> {
        match direction {
            Direction::Up => {
                if coord.y == 0 {
                    None
                }
                else {
                    self.get_tile_by_coordinates(Coordinate::new(coord.x, coord.y - 1))
                }
            },
            Direction::Down => self.get_tile_by_coordinates(Coordinate::new(coord.x, coord.y + 1)),
            Direction::Left => {
                if coord.x == 0 {
                    None
                }
                else {
                    self.get_tile_by_coordinates(Coordinate::new(coord.x - 1, coord.y))
                }
            },
            Direction::Right => self.get_tile_by_coordinates(Coordinate::new(coord.x + 1, coord.y)),
        }
    }

    fn to_coords(&self,idx: usize) -> Coordinate<usize> {
        Coordinate::new(idx % self.width, idx / self.width)
    }

    fn to_index(&self, coord: Coordinate<usize>) -> usize {
        (coord.y * self.width) + coord.x
    }
    fn draw(&self) {
        for i in 0..self.width {
            println!("{}", self.tiles[i * self.width..(i + 1) * self.width].iter().map(|t| t.value).collect::<String>());
        }
        println!("===============");
    }
    fn get_print_time(&self) -> usize {
        let mut print_time = 0;
        for trace in &self.tiles {
            print_time += trace.get_print_time(self);
        }
        print_time
    }
    
}



