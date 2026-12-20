// Copyright 2026 The fixedbitset-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random runs of calls on a `FixedBitSet`, with what the Rust crate's set gives and holds after each call. No
// call here panics.
//
// A line is `CALL A B NUMBERS = ANSWER HELD`. Lists are numbers with commas between them, and `-` is an empty one.
// HELD is the length of the set and then the numbers in it.

#[path = "../../vector_test/src/calls.rs"]
mod calls;

use fixedbitset::FixedBitSet;
use std::fmt::Write;

struct Random(u64);

impl Random {
    fn word(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, limit: usize) -> usize {
        (self.word() % limit as u64) as usize
    }

    // Often at the edge of a word or of two.
    fn length(&mut self, most: usize) -> usize {
        let near = [0, 1, 63, 64, 65, 127, 128, 129, 191, 192, 193, 255, 256, 257, 320, 383, 384];
        match self.below(3) {
            0 => near[self.below(near.len())].min(most),
            _ => self.below(most + 1),
        }
    }

    // No, few, many or all of the numbers below `len`, or the runs between some of them.
    fn numbers(&mut self, len: usize) -> Vec<usize> {
        let one_in = [1, 2, 3, 20, 100][self.below(5)];
        match self.below(8) {
            0 => Vec::new(),
            1 => {
                let mut inside = false;
                (0..len).filter(|_| {
                    inside ^= self.below(40) == 0;
                    inside
                }).collect()
            }
            2 => (0..len).filter(|_| self.below(100) > 0).collect(),
            _ => (0..len).filter(|_| self.below(one_in) == 0).collect(),
        }
    }
}

fn shown(numbers: &[usize]) -> String {
    if numbers.is_empty() {
        return "-".to_string();
    }
    let words: Vec<String> = numbers.iter().map(|x| x.to_string()).collect();
    words.join(",")
}

const ONE_NUMBER: [&str; 7] = ["insert", "remove", "put", "toggle", "set", "copy_bit", "contains"];
const RANGE: [&str; 6] = ["insert_range", "remove_range", "toggle_range", "set_range", "ask_range", "ask_range"];
const NO_NUMBER: [&str; 6] = ["ask", "as_slice", "ones", "into_ones", "zeroes", "shown"];
const TWO_SETS: [&str; 16] = [
    "compare",
    "compare",
    "union_with",
    "intersect_with",
    "difference_with",
    "symmetric_difference_with",
    "and_assign",
    "or_assign",
    "xor_assign",
    "and",
    "or",
    "xor",
    "union",
    "intersection",
    "difference",
    "symmetric_difference",
];

fn run(random: &mut Random, most: usize, calls: usize, out: &mut String) {
    let mut set = FixedBitSet::new();
    for turn in 0..calls {
        let len = set.len();
        let (mut a, mut b) = (0, 0);
        let mut numbers = Vec::new();
        let name = match random.below(if turn == 0 { 5 } else { 40 }) {
            0 => {
                a = random.length(most);
                // Without bits past the length, which the crate would leave in the last word.
                numbers = (0..random.below(a / 64 + 3)).map(|_| random.word() as usize).collect();
                if let Some(last) = numbers.get_mut(a / 64) {
                    *last &= (1 << (a % 64)) - 1;
                }
                "with_capacity_and_blocks"
            }
            1 | 2 => {
                a = random.length(most);
                "with_capacity"
            }
            3 => {
                let limit = random.length(most);
                numbers = random.numbers(limit);
                "from_iter"
            }
            4 => "new",
            5 | 6 => {
                a = random.length(most);
                "grow"
            }
            7 => {
                a = random.below(most);
                "grow_and_insert"
            }
            8 => {
                let limit = random.length(most);
                numbers = random.numbers(limit);
                numbers.reverse();
                "extend"
            }
            9 => "clear",
            10..=14 if len > 0 => {
                a = random.below(len);
                let name = ONE_NUMBER[random.below(7)];
                b = match name {
                    "set" => random.below(2),
                    "copy_bit" => {
                        let to = a;
                        a = random.below(len + 70);
                        to
                    }
                    _ => 0,
                };
                name
            }
            15..=20 => {
                a = random.length(len);
                b = a + random.length(len - a);
                let name = RANGE[random.below(6)];
                if name == "set_range" {
                    numbers.push(random.below(2));
                }
                name
            }
            21..=26 => {
                a = random.below(256);
                NO_NUMBER[random.below(6)]
            }
            _ => {
                a = if random.below(3) == 0 { len } else { random.length(most) };
                numbers = random.numbers(a);
                if random.below(3) == 0 {
                    // Some of the set's own, so that the two are often equal, or one is in the other.
                    numbers = set.ones().filter(|&number| number < a).collect();
                    if random.below(2) == 0 {
                        let without = random.below(a + 1);
                        numbers.retain(|&number| number != without);
                    }
                }
                let name = TWO_SETS[random.below(16)];
                b = match name {
                    "and_assign" | "or_assign" | "xor_assign" => random.below(2),
                    "union" | "intersection" | "difference" | "symmetric_difference" => random.below(256),
                    _ => 0,
                };
                name
            }
        };
        let answer = calls::call(&mut set, name, a, b, &numbers).unwrap();
        let held = calls::held(&set);
        writeln!(out, "{name} {a} {b} {} = {} {}", shown(&numbers), shown(&answer), shown(&held)).unwrap();
    }
}

fn main() {
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    let mut out = String::new();
    for _ in 0..1000 {
        run(&mut random, 10, 40, &mut out);
        run(&mut random, 64, 40, &mut out);
        run(&mut random, 130, 60, &mut out);
        run(&mut random, 400, 60, &mut out);
    }
    print!("{out}");
}
