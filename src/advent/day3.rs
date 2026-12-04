pub fn run(values: &Vec<usize>, width: usize, part: i32) -> i32 {
    let mut square_count = 0;

    for i in 0..values.len() {
        let anchor_idx = values[i];
        let curr_end_of_row = anchor_idx + (width - (anchor_idx % width));

        for j in i+1..values.len() {
            let next_idx = values[j];

            if !is_x_greater_than(anchor_idx, next_idx, width) {
                continue;
            }
            let (x, y) = to_coords(anchor_idx, width);
            
            /*if is_in_row(anchor_idx, next_idx,width) {
                continue;
            }*/
            let (vx, vy) = vector_to(anchor_idx, next_idx, width);

            if part == 1 && (vx != 0 && vy != 0) {
                continue;
            }

            let mut next_point = (x, y);
            
            // Point 2
            if next_point.0 + vx > width || next_point.1 + vy > width {
                continue;
            }
            next_point = (next_point.0 + vx, next_point.1 + vy);
            
            if !values.contains (&to_idx(next_point.0, next_point.1, width)) {
                continue;
            }
            // Point 3
            if next_point.0 < vy || next_point.1 + vx > width {
                continue;
            }

            next_point = (next_point.0 - vy, next_point.1 + vx);

            if !values.contains (&to_idx(next_point.0, next_point.1, width)) {
                continue;
            }

            // Point 4
            if next_point.0 < vx || next_point.1 < vy {
                continue;
            }

            next_point = (next_point.0 - vx, next_point.1 - vy);

            if !values.contains (&to_idx(next_point.0, next_point.1, width)) {
                continue;
            }
            
            square_count += 1;
        }    
        
    }

    square_count //+ run(&values, width)
}

// -------------- Helpers -----------------
fn is_in_row(idx1: usize, idx2: usize, row_width: usize) -> bool {
    idx1 / row_width == idx2 / row_width
}

fn to_coords(idx: usize, width: usize) -> (usize, usize) {
    (idx % width, idx / width)
}
fn to_idx(x: usize, y: usize, width: usize) -> usize {
    // println!("Idx: {} {} {}", x, y, (y * width) + x);
    (y * width) + x
}
fn vector_to(idx1: usize, idx2: usize, width: usize) -> (usize, usize) {
    let (x1, y1) = to_coords(idx1, width);
    let (x2, y2) = to_coords(idx2, width);
    
    (x2.abs_diff(x1), y2.abs_diff(y1))
}
fn is_x_greater_than(idx1: usize, idx2: usize, width: usize) -> bool {
    to_coords(idx2, width).0 > to_coords(idx1, width).0
}