// Copyright 2026 The fixedbitset-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the runs of calls in the files named on the command line, which tests/oracle wrote. It compares what each
// call gives and leaves with what the Rust crate's set gave and had.

mod calls;

use fixedbitset::FixedBitSet;
use std::hash::{DefaultHasher, Hash, Hasher};

fn number(shown: &str) -> usize {
    let mut n: usize = 0;
    for c in shown.bytes() {
        n = n * 10 + (c - b'0') as usize;
    }
    n
}

fn numbers(shown: &str) -> Vec<usize> {
    if shown == "-" { Vec::new() } else { shown.split(',').map(number).collect() }
}

// Whether the call gives and leaves what the line says.
fn passes(set: &mut FixedBitSet, line: &str) -> bool {
    let words: Vec<&str> = line.split(' ').collect();
    let answer = calls::call(set, words[0], number(words[1]), number(words[2]), &numbers(words[3]));
    answer == Some(numbers(words[5])) && calls::held(set) == numbers(words[6])
}

// Bits of the blocks past the length aren't in the set. The Rust crate would keep them.
fn bits_past_the_length() {
    let set = FixedBitSet::with_capacity_and_blocks(4, [0xff, 0xff]);
    assert!(set.as_slice() == [0x0f]);
    assert!(set.is_full() && set.count_ones(..) == 4 && set.ones().count() == 4);
    assert!(set == FixedBitSet::with_capacity_and_blocks(4, [0x0f]));
}

fn hash_of(set: &FixedBitSet) -> u64 {
    let mut hasher = DefaultHasher::new();
    set.hash(&mut hasher);
    hasher.finish()
}

// What the runs of calls leave out.
fn other_traits() {
    let empty = FixedBitSet::default();
    assert!(empty.is_empty() && empty == FixedBitSet::new());
    let mut set: FixedBitSet = [1, 64].into_iter().collect();
    let same = set.clone();
    assert!(hash_of(&set) == hash_of(&same));
    set.grow(66);
    assert!(set != same && hash_of(&set) != hash_of(&same));
    set.remove_range(5..=65);
    assert!(format!("{set:?}").starts_with("0100") && set.count_ones(0..=1) == 1);
}

fn main() {
    bits_past_the_length();
    other_traits();
    let (mut passed, mut failed) = (0, 0);
    for path in std::env::args().skip(1) {
        let mut set = FixedBitSet::new();
        for line in std::fs::read_to_string(&path).unwrap().lines() {
            if passes(&mut set, line) {
                passed += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    println!("failed: {line}");
                }
            }
        }
    }
    println!("{passed} passed, {failed} failed");
    if passed == 0 || failed > 0 {
        std::process::exit(1);
    }
}
