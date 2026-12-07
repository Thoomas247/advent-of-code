use std::collections::HashSet;

enum Op {
    Append(String),
    Mult(u64),
    Div(u64),
    Replace { from: String, to: String },
    Octal,
    Back,
}

fn parse(s: &str) -> Op {
    let inner = &s[1..s.len() - 1];

    if inner == "oct" {
        return Op::Octal;
    }

    if inner == "bksp" {
        return Op::Back;
    }

    if let Some(a) = inner.strip_prefix('*') {
        return Op::Mult(a.parse().unwrap());
    }

    if let Some(a) = inner.strip_prefix('/') {
        return Op::Div(a.parse().unwrap());
    }

    if let Some((a, b)) = inner.split_once("->") {
        return Op::Replace {
            from: a.into(),
            to: b.into(),
        };
    }

    Op::Append(inner.into())
}

fn eval(v: u64, op: &Op) -> u64 {
    match op {
        Op::Append(a) if v == 0 => a.parse().unwrap(),
        Op::Append(a) => format!("{v}{a}").parse().unwrap(),
        Op::Mult(a) => v * a,
        Op::Div(a) => v / a,
        Op::Replace { from, to } => v.to_string().replace(from.as_str(), to).parse().unwrap(),
        Op::Octal => format!("{v:o}").parse().unwrap(),
        Op::Back => v / 10,
    }
}

fn try_eval(v: u64, op: &Op) -> Option<u64> {
    const MAX_RESULT: u64 = 9999;

    let result = eval(v, &op);

    (result <= MAX_RESULT).then_some(result)
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("Failed to read file");
    let ops: Vec<Op> = input.split_whitespace().map(parse).collect();

    {
        let mut seen: HashSet<u64> = HashSet::from([0]);
        let mut current: HashSet<u64> = HashSet::from([0]);

        for _ in 0..3 {
            let next: HashSet<u64> = current
                .iter()
                .flat_map(|&v| ops.iter().map(move |op| eval(v, op)))
                .collect();

            // remove seen from next before making it current
            current = next.difference(&seen).copied().collect();

            seen.extend(&next);
        }

        println!("Part 1: {}", seen.iter().sum::<u64>());
    }

    {
        let mut seen: HashSet<u64> = HashSet::from([0]);
        let mut current: HashSet<u64> = HashSet::from([0]);

        while !current.is_empty() {
            let next: HashSet<u64> = current
                .iter()
                .flat_map(|&v| ops.iter().filter_map(move |op| try_eval(v, op)))
                .collect();

            // remove seen from next before making it current
            current = next.difference(&seen).copied().collect();

            seen.extend(&next);
        }

        println!("Part 2: {}", seen.iter().sum::<u64>());
    }
}
