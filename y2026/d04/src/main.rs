fn fits(barcode: &[u8], pattern: &mut [u8]) -> bool {
    for (i, c) in barcode.iter().enumerate() {
        let pattern_len = pattern.len();
        let pattern_c = &mut pattern[i % pattern_len];

        // pattern slot not filled yet, fill it as needed
        if *pattern_c == b'?' {
            *pattern_c = *c;
        }

        // pattern slot can be anything, continue
        if *c == b'?' {
            continue;
        }

        // pattern needs to be larger
        if *pattern_c != *c {
            return false;
        }
    }

    true
}

fn solve(barcode: &[u8]) -> usize {
    for l in 1..=barcode.len() {
        let mut pattern = vec![b'?'; l];

        if fits(barcode, &mut pattern) {
            return l;
        }
    }

    panic!();
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("Failed to read file");

    let total: usize = input.lines().map(|l| solve(l.as_bytes())).sum();
    println!("Part 1: {}", total);

    let barcode: String = input.lines().collect();
    println!("Part 2: {}", solve(barcode.as_bytes()));
}
