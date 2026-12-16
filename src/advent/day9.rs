use crate::advent::{common::convert_to_char_arr, *};

static WIDTH: usize = 0;

pub fn run(input: &Vec<String>) {
    let char_arr: Vec<char> = convert_to_char_arr(input);
    let mut board = Board::new(char_arr);
    
    let width = board.width;

    resolve_coordinate(&mut board);

    println!("Part 1 Board:");
    board.draw();
    println!("Print time: {}", board.get_print_time());

    full_solve (&mut board);

    println!("Part 2 Board:");
    board.draw();
    println!("Print time: {}", board.get_print_time())
    /*for i in 0..board.tiles.len() {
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
    */

    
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
#[derive(Clone, Debug)]
struct Trace {
    value: char,
    position: Coordinate<usize>,
    connections: Vec<Direction>,
}
impl Trace {
    pub fn new(value: char, position: Coordinate<usize>) -> Self {
        Self { 
            value: value,
            position: position,
        
            connections: match value {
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
    }
    fn set_value (&mut self, value: char) {
        self.value = value;
    }
    fn can_connect(&self, direction: Direction) -> bool {
        
        let res = self.get_connections().contains(&direction.opposite());
        
        res
    }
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
        let mut must_haves: Vec<Direction> = Vec::new();
        let directions = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

        let mut nonwild_count = 0;

        directions.iter().for_each(|dir| {
            let tile = board.get_tile_in_direction(self.position, *dir);

            if !tile.is_none() {
                let tile = tile.unwrap();
                if tile.value == '.' {
                    values.push(*dir);
                }
                else if tile.can_connect(*dir) {
                    must_haves.push(*dir);
                }
               
            }
        });

        if must_haves.len() == 2 {
            return must_haves;
        }
        
        values.append(&mut must_haves);
        values
    }
    fn get_possible_values(&self, board: &Board) -> Vec<char> {
        let mut values: Vec<char> = Vec::new();

        let mut dir_vals: Vec<Direction> = Vec::new();
        let mut must_haves: Vec<Direction> = Vec::new();
        let dirs = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

        dirs.iter().for_each(|dir| {
            let tile = board.get_tile_in_direction(self.position, *dir);

            if !tile.is_none() {
                let tile = tile.unwrap();
                //println!("{:?} = {:?}", *dir, tile.value);
                if tile.value == '.' {
                    dir_vals.push(*dir);
                }
                else if tile.can_connect(*dir) {
                    
                    must_haves.push(*dir);
                }
               
            }
        });
    
        let mut valid_pairs: Vec<[Direction;2]> = Vec::new();

        
        if must_haves.len() == 2 {
            valid_pairs.push([must_haves[0], must_haves[1]]);
        }
        else {
            for d1 in &dir_vals {
                for d2 in &must_haves {
                    valid_pairs.push([*d1, *d2]);
                }
            }
        }

        //println!("({:?} - {}) Valid dir: {:?}, {:?} = {:?}", self.position, self.value, must_haves, dir_vals, valid_pairs);
        for directions in valid_pairs {
if directions.contains(&Direction::Up) && directions.contains(&Direction::Left) {
            values.push('J');
        }
        if directions.contains(&Direction::Up) && directions.contains(&Direction::Down) {
            values.push('|');
        }
        if directions.contains(&Direction::Up) && directions.contains(&Direction::Right) {
            values.push('L');
        }
        if directions.contains(&Direction::Left) && directions.contains(&Direction::Down) {
            values.push('7');
        }
        if directions.contains(&Direction::Left) && directions.contains(&Direction::Right) {
            values.push('-');
        }
        if directions.contains(&Direction::Down) && directions.contains(&Direction::Right) {
            values.push('F');
        }
        }
        
        
        //println!("{:?} Values: {:?}", self.position, values);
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
            let surrounding_tiles: [Option<Trace>; 4] = board.get_surrounding_traces(self.position);
            //println!("ST: {:?}", surrounding_tiles);

            let mut non_empty_directions: Vec<Direction> = Vec::new();
            let directions = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

            for i in 0..surrounding_tiles.len() {
                let trace = &surrounding_tiles[i];

                if let Some(t) = trace {
                    if t.value != '#' && t.value != '.' {
                        if t.can_connect(directions[i]) {
                            non_empty_directions.push(directions[i]);
                            //println!("Pushing {} - {:?}", t.value, directions[i]);
                        } 
                        
                    }
                }
            }
            //println!("Non empty: {:?}", non_empty_directions);
            if non_empty_directions.len() == 2 {
            
                let value = self.match_direction_pair(non_empty_directions[0], non_empty_directions[1]);
                /*if value != None {
                    println!("Trace: {:?} -> {}", self.position, value.unwrap());
                }*/
                return value 
            }
            
            
            None
            

        }
    }
}

#[derive(Clone)]
struct Board {
    tiles: Vec<Trace>,
    width: usize,
}


fn full_solve(board: &mut Board) {
    let mut explored: Vec<(Coordinate<usize>, char)> = Vec::new();
    let mut unexplored: Vec<(Coordinate<usize>, char)> = Vec::new();

    let mut solved = false;
    let mut i = 0;

    let unsolved_traces = board.get_tiles_of_value('.');
    //println!("UNSOLVED: {:?}", unsolved_traces);
    //return;
    let first_trace = &unsolved_traces[0];
    
    for v in first_trace.get_possible_values(board) {
        unexplored.push((first_trace.position, v));
    }
    
    let mut curr_index = 1;

    let mut last_explored: Coordinate<usize> = first_trace.position;
    let mut popped = false;
    let mut first= true;
    //for board
    while !solved {
        if unexplored.len() == 0 {
            solved = true;
            continue;
        }
        //println!("\n\nIDX: {}\n", curr_index);
        //println!("EXPLORED: {:?}", explored);
        //println!("UNEXPLORED: {:?}", unexplored);
        board.draw();

        let (pos, val) = unexplored.pop().unwrap();
        let idx = board.to_index(pos);
    
        let trace = board.get_tile_by_index(idx);
        
        for i in 0..unsolved_traces.len() {
            let t = &unsolved_traces[i];

            if t.position.x == pos.x && t.position.y == pos.y {
                curr_index = i;
                break;
            }
        }
        /* 
        if popped {
            let mut last_explored_trace = &unsolved_traces[curr_index];
            if last_explored_trace.position == pos {
                curr_index -= 1;
            }   
        }*/
        //popped = false;

        board.set_tile_at_index(idx, val);
        //explored.push((pos, val));
       //println!("New val: {:?}, {:?}", pos, val);

        /*if board.contains_closed_loop(pos) {
            board.set_tile_at_index(idx, '.');
            //last_explored = explored.pop().unwrap().0;
            //popped = true;
            continue;
        }*/
        if curr_index >= unsolved_traces.len() {
            solved = true;
            continue;
        }

        let next_trace = &unsolved_traces[curr_index + 1];
        //curr_index += 1;

        let values: Vec<char> = next_trace.get_possible_values(board);
        println!("[{:?}] Next possible vals: {:?}", next_trace.position, values);
        if values.len() == 0 || board.contains_closed_loop(pos) {
            println!("CLOSED LOOP!");
            board.set_tile_at_index(idx, '.');
            //curr_index -= 1;
            //last_explored = explored.pop().unwrap().0;
            //popped = true;
        }
        else {
            for v in &values {
                unexplored.push((next_trace.position, *v));
            }
        }
    
    }
        
        
        
        
}

fn resolve_coordinate(board: &mut Board) {
    board.set_tile_at_index(0, 'F');
    board.set_tile_at_index(board.width - 1, '7');
    board.set_tile_at_index(board.width * (board.width - 1), 'L');
    board.set_tile_at_index((board.width * board.width) - 1, 'J');

    
    //let obstructed: Vec<Trace> = board.get_tiles_of_value('#');

    let tile_order = ['#', 'F', 'J', '7', 'L', '-', '|', '.'];
    let directions = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

    let mut last_pass: Board = Board::new(vec![]);

    while !board.equals(&last_pass) {
      
        last_pass = board.clone();
        for c in tile_order {
        let tile_set: Vec<Trace> = board.get_tiles_of_value(c);

        for trace in tile_set {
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
    }
    
    
}
impl Board {
    fn new(tiles: Vec<char>) -> Board {
        let width = (tiles.len() as f64).sqrt() as usize;
        let mut board_tiles: Vec<Trace> = Vec::new();
        for i in 0..tiles.len() {
            let coord = Coordinate::new(i % width, i / width);
            board_tiles.push(Trace::new(tiles[i], coord));
        }
        Board { tiles: board_tiles, width }
    }
    fn contains_closed_loop(&self, coord: Coordinate<usize>) -> bool {
        let trace = self.get_tile_by_coordinates(coord);
        let mut explored: Vec<Coordinate<usize>> = Vec::new();

        if let Some(t) = trace {
            if t.value == '.' {
                return false;
            }
            let move_dir = t.get_connections();
            if move_dir.len() == 0 {
                return false;
            }
            let return_value = self.closed_loop_helper(coord, Some(move_dir[0]), &mut explored);

            return return_value;
        }
    
        false
    }
    fn closed_loop_helper (&self, coord: Coordinate<usize>, move_dir: Option<Direction>, explored: &mut Vec<Coordinate<usize>>) -> bool {
        if move_dir.is_none() {
            return false;
        }
   
        let moved = move_dir.unwrap();
        let move_trace = match moved {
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
        };

        if move_trace.is_none() {
            return false;
        }
        let trace = move_trace.unwrap();

        if trace.value == '.' {
            return false;
        }
        
        for i in 0..explored.len() {
            let coord = explored[i];
            if coord.x == trace.position.x && coord.y == trace.position.y {
                return true;
            }
        }
        explored.push(coord);

        let mut next_dir: Option<Direction> = None;
        
        for dir in &trace.get_connections() {
            if *dir == moved.opposite() {
                continue;
            }
            next_dir = Some(*dir);
        }
        
        self.closed_loop_helper(trace.position, next_dir, explored)
    }
    fn equals (&self, other: &Board) -> bool  {
        if other.tiles.len() != self.tiles.len() {
            return false;
        }
        for i in 0..self.tiles.len() {
            if self.tiles[i].value != other.tiles[i].value {
                return false;
            }
        }
        return true;
    }
    fn set_tile(&mut self, coord: Coordinate<usize>, value: char) {
        let idx = self.to_index(coord);
        if idx >= self.tiles.len() {
            return;
        }
        self.tiles[idx].value = value;
        
    }
    fn set_tile_at_index(&mut self, idx: usize, value: char) {
        if idx >= self.tiles.len() {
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
        self.tiles.get(idx).cloned()
    }
    fn get_tile_by_coordinates(&self, coord: Coordinate<usize>) -> Option<Trace> {
        if coord.x >= self.width || coord.y >= self.width {
            return None;
        }
        
        self.tiles.get(self.to_index(coord)).cloned()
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
    fn get_possible_values (&self, coord: Coordinate<usize>) -> Vec<char> {
        let mut values: Vec<char> = Vec::new();

        let trace_option = self.get_tile_by_coordinates(coord);

        if let Some(trace) = trace_option {
            let directions = trace.get_valid_directions(self);
            
            if directions.contains(&Direction::Up) && directions.contains(&Direction::Left) {
                values.push('J');
            }
            if directions.contains(&Direction::Up) && directions.contains(&Direction::Down) {
                values.push('|');
            }
            if directions.contains(&Direction::Up) && directions.contains(&Direction::Right) {
                values.push('L');
            }
            if directions.contains(&Direction::Left) && directions.contains(&Direction::Down) {
                values.push('7');
            }
            if directions.contains(&Direction::Left) && directions.contains(&Direction::Right) {
                values.push('-');
            }
            if directions.contains(&Direction::Down) && directions.contains(&Direction::Right) {
                values.push('F');
            }
        }
        //println!("Values: {:?}", values);
        values
    }
    fn get_surrounding_traces(&self, coord: Coordinate<usize>) -> [Option<Trace>; 4] {
        let mut tiles = [const { None }; 4];
        let directions = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

        let mut i = 0;
        for direction in directions {
            let tile = self.get_tile_in_direction(coord, direction);
            if !tile.is_none() {
                tiles[i] = tile;
            }
            else {
                tiles[i] = None;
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



