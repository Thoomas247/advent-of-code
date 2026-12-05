use std::{
    fs::File,
    io::{BufRead, BufReader},
};

const NUM_IDS: usize = 1000;
const MAX_LINE_LENGTH: usize = 5;

fn main() {
    let filename = "input.txt";
    let file = File::open(filename).expect("Failed to open file");
    let mut reader = BufReader::new(&file);
    let mut buf = String::with_capacity(MAX_LINE_LENGTH);
    let mut freqs = [0u16; NUM_IDS];

    while reader.read_line(&mut buf).expect("Failed to read line") > 0 {
        let id: usize = buf[..3].parse().expect("Failed to parse number");
        freqs[id] += 1;
        buf.clear();
    }

    let mut sorted: Vec<(usize, &u16)> =
        freqs.iter().enumerate().filter(|(_, f)| **f != 0).collect();
    sorted.sort_by(|(_, a), (_, b)| a.cmp(b));

    let highest_mult = sorted.iter().rev().take(3).fold(1, |t, (id, _)| t * id);
    let lowest_mult = sorted.iter().take(3).fold(1, |t, (id, _)| t * id);

    println!("Highest: {}\nLowest: {}", highest_mult, lowest_mult);
}
