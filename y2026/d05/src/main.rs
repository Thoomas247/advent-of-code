enum Op {
    Append(u8),
    Mult(u8),
    Div(u8),
    Replace { from: u8, to: u8 },
    Octal,
    Back,
}

const DISPLAY_MAX: usize = 1000;
const SLOT_EMPTY: u8 = 0;
const DISPLAY_SIZE: usize = 3;

type Display = [u8; DISPLAY_SIZE];

fn digit_to_int(c: u8) -> u32 {
    (c - b'0') as u32
}

fn display_to_int(display: &Display) -> u32 {
    let filled_len = display
        .iter()
        .position(|x| *x == SLOT_EMPTY)
        .unwrap_or(display.len());

    atoi::atoi::<u32>(&display[..filled_len]).expect("Failed to parse display")
}

fn int_to_display(num: u32) -> Display {
    let num_str = num.to_string();
    let mut display = [SLOT_EMPTY; DISPLAY_SIZE];

    display.copy_from_slice(num_str.as_bytes());
    return display;
}

fn parse(s: &[u8]) -> Op {
    let inner = &s[1..s.len() - 1];

    if inner.len() == 1 {
        return Op::Append(inner[0]);
    }

    if inner.len() == 2 {
        let op = inner[0];
        let operand = inner[1];

        if op == b'*' {
            return Op::Mult(operand);
        }

        if op == b'/' {
            return Op::Div(operand);
        }
    }

    if inner == b"oct" {
        return Op::Octal;
    }

    if inner == b"bksp" {
        return Op::Back;
    }

    if &inner[1..3] == b"->" {
        let from = inner[0];
        let to = inner[3];
        return Op::Replace { from, to };
    }

    panic!("Failed to parse operation");
}

fn eval(display: &mut Display, op: &Op) {
    match op {
        Op::Append(c) => {
            if display[0] == b'0' {
                display[0] = *c;
            } else {
                let slot = display
                    .iter_mut()
                    .find(|d| **d == SLOT_EMPTY)
                    .expect("Invalid op for this state");
                *slot = *c;
            }
        }
        Op::Mult(c) => {
            let multiplier = digit_to_int(*c);
            let display_val = display_to_int(display);
            *display = int_to_display(multiplier * display_val);
        }
        Op::Div(c) => {
            let divider = digit_to_int(*c);
            let display_val = display_to_int(display);
            *display = int_to_display(display_val / divider);
        }
        Op::Replace { from, to } => {
            for c in display {
                if c == from {
                    *c = *to;
                }
            }
        }
        Op::Octal => {
            let display_value = display_to_int(display);
            let new_value = format!("{display_value:o}").parse().unwrap();
            *display = int_to_display(new_value);
        }
        Op::Back => {
            if let Some(slot) = display.iter_mut().rfind(|x| **x != SLOT_EMPTY) {
                *slot = SLOT_EMPTY;
            }
        }
    }
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("Failed to read file");

    let ops: Vec<Op> = input.split(' ').map(|s| parse(s.as_bytes())).collect();

    let already_displayed = [false; DISPLAY_MAX];

    for (i1, op1) in ops.iter().enumerate() {
        for (i2, op2) in ops[i1..].iter().enumerate() {
            for op3 in &ops[i2..] {
                let mut display = [b'0', SLOT_EMPTY, SLOT_EMPTY];
                eval(&mut display, op1);
                eval(&mut display, op2);
                eval(&mut display, op3);
            }
        }
    }
}
