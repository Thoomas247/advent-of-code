enum TryResult {
    Fail { at: usize, expected: u8 },
    Success,
}

fn try_pattern(barcode: &[u8], pattern: &[u8]) -> TryResult {
    let mut pattern_index = 0;

    for (i, c) in barcode.iter().enumerate() {
        if *c != b'?' && pattern[pattern_index] != *c {
            return TryResult::Fail {
                at: i,
                expected: *c,
            };
        }

        pattern_index = (pattern_index + 1) % pattern.len();
    }

    TryResult::Success
}

fn solve(barcode: &[u8]) -> usize {
    let mut pattern: Vec<u8> = Vec::with_capacity(barcode.len());
    pattern.push(b'?');

    // try pattern
    while let TryResult::Fail { at, expected } = try_pattern(barcode, &pattern) {
        let pattern_index = at % pattern.len();

        if pattern[pattern_index] == b'?' {
            pattern[pattern_index] = expected;
        } else {
            // pattern needs expanding
            let new_len = pattern.len() + 1;
            pattern.clear();
            pattern.resize(new_len, b'?');
        }
    }

    pattern.len()
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("Failed to read file");

    let total: usize = input.lines().map(|l| solve(l.as_bytes())).sum();
    println!("Part 1: {}", total);

    let barcode: String = input.lines().collect();
    println!("Part 2: {}", solve(barcode.as_bytes()));
}
