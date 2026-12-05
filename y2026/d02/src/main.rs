use std::{
    fs::File,
    io::{BufRead, BufReader},
};

const NUM_COLORS: u64 = 6;

fn color_score(c: char) -> u64 {
    return match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid color"),
    };
}

fn color_sort_score(c: char) -> u64 {
    return match c {
        'r' => 0,
        'o' => 5,
        'y' => 4,
        'g' => 3,
        'b' => 2,
        'v' => 1,
        _ => panic!("Invalid color"),
    };
}

fn distance_to(from: char, to: char) -> u64 {
    let from_score = color_score(from);
    let to_score = color_score(to);

    if from_score == to_score {
        NUM_COLORS
    } else if from_score < to_score {
        to_score - from_score
    } else {
        // back to 'r', then up to 'to'
        (NUM_COLORS - from_score) + to_score
    }
}

fn main() {
    let filename = "input.txt";
    let file = File::open(filename).expect("Failed to open file");
    let mut reader = BufReader::new(&file);
    let mut path = String::new();
    reader.read_line(&mut path).expect("Failed to read file");

    assert!(path.ends_with("\r\n"));
    path.truncate(path.len() - 2);

    {
        let mut total = 0;
        let mut from = 'r';
        for to in path.chars() {
            total += distance_to(from, to);
            from = to;
        }

        println!("Normal length: {}", total);
    }

    {
        let mut path: Vec<char> = path.chars().collect();
        path.sort_by(|a, b| color_sort_score(*a).cmp(&color_sort_score(*b)));

        let mut total = 0;
        let mut from = 'r';
        for to in path {
            total += distance_to(from, to);
            from = to;
        }

        println!("Maximized length: {}", total);
    }
}
