use std::{
    fs::File,
    io::{BufReader, Read},
};

fn is_tree(c: u8) -> bool {
    return c == b'#';
}

fn thing_at(map: &Vec<u8>, num_cols: isize, num_rows: isize, col: isize, row: isize) -> u8 {
    if col < 0 || row < 0 || col >= num_cols || row >= num_rows {
        return b'.';
    }

    let index = row * num_cols + col;
    return map[index as usize];
}

fn main() {
    let filename = "input.txt";
    let file = File::open(filename).expect("Failed to open file");
    let mut reader = BufReader::new(&file);

    let mut buf: Vec<u8> = Vec::new();
    reader.read_to_end(&mut buf).expect("Failed to read file");

    let num_cols = buf
        .iter()
        .position(|x| *x == b'\n' || *x == b'\r')
        .expect("Could not find number of columns") as isize;

    let map: Vec<u8> = buf
        .iter()
        .filter(|x| **x != b'\n' && **x != b'\r')
        .copied()
        .collect();

    let num_rows = map.len() as isize / num_cols;

    let mut num_squares = 0;
    let mut num_rotated_squares = 0;
    for row in 0..num_rows {
        for col in 0..num_cols {
            let thing = thing_at(&map, num_cols, num_rows, col, row);
            if is_tree(thing) {
                // axis-aligned check
                for next_col in (col + 1)..num_cols {
                    let next_thing = thing_at(&map, num_cols, num_rows, next_col, row);
                    if is_tree(next_thing) {
                        let square_len = next_col - col;

                        let bottom_left_thing =
                            thing_at(&map, num_cols, num_rows, col, row + square_len);

                        let bottom_right_thing =
                            thing_at(&map, num_cols, num_rows, col + square_len, row + square_len);

                        if is_tree(bottom_left_thing) && is_tree(bottom_right_thing) {
                            num_squares += 1;
                        }
                    }
                }

                // all rotations check
                for dx in 1..(num_cols - col) {
                    for dy in 0..(num_rows - row) {
                        let p2 = thing_at(&map, num_cols, num_rows, col + dx, row + dy);
                        let p3 = thing_at(&map, num_cols, num_rows, col + dx - dy, row + dy + dx);
                        let p4 = thing_at(&map, num_cols, num_rows, col - dy, row + dx);

                        if is_tree(p2) && is_tree(p3) && is_tree(p4) {
                            num_rotated_squares += 1;
                        }
                    }
                }
            }
        }
    }

    println!("Axis-aligned: {}", num_squares);
    println!("All: {}", num_rotated_squares);
}
