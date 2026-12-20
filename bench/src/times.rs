// Copyright 2026 The fixedbitset-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times a set with room for 128, 1024 and 65536 numbers. This file also compiles against the Rust crate `fixedbitset`,
// with which it compares: see README.md.

use fixedbitset::FixedBitSet;
use std::hint::black_box;
use std::time::Instant;

// The best of a few runs, each of which does `rounds` rounds of about `work` steps.
fn report<F: FnMut(usize) -> usize>(name: &str, size: usize, work: usize, mut run: F) {
    let rounds = 20_000_000 / (work + 20);
    let mut best = u64::MAX;
    for _ in 0..7 {
        let start = Instant::now();
        black_box(run(rounds));
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    let tenths = best * 10 / rounds as u64;
    println!("{:<34} {:>5} {:>7}.{} ns", name, size, tenths / 10, tenths % 10);
}

// Numbers below `size` in no order, about one in `one_in` of them.
fn some(size: usize, one_in: usize, mut seed: usize) -> Vec<usize> {
    let mut numbers: Vec<usize> = Vec::new();
    for _ in 0..size / one_in {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        numbers.push(seed % size);
    }
    numbers
}

fn set_of(size: usize, numbers: &[usize]) -> FixedBitSet {
    let mut set = FixedBitSet::with_capacity(size);
    for &number in numbers {
        set.insert(number);
    }
    set
}

pub fn all() {
    for size in [128, 1024, 65536] {
        let words = size / 64;
        let numbers = some(size, 16, 0x9E37_79B9_7F4A_7C15);
        let numbers: &[usize] = &numbers;
        let sparse = set_of(size, numbers);
        let dense = set_of(size, &some(size, 1, 0x2545_F491_4F6C_DD1D));
        let count = numbers.len();

        // Rattle checks a `+` here and a Rust release build doesn't, so the loops add without a check.
        report("insert one", size, count, |rounds| {
            let mut set = FixedBitSet::with_capacity(size);
            for _ in 0..rounds {
                for &number in black_box(numbers) {
                    set.insert(number);
                }
            }
            black_box(&set).len()
        });
        report("put one", size, count, |rounds| {
            let mut set = FixedBitSet::with_capacity(size);
            let mut sum: usize = 0;
            for _ in 0..rounds {
                for &number in black_box(numbers) {
                    sum = sum.wrapping_add(set.put(number) as usize);
                }
            }
            sum
        });
        report("contains one", size, count, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                let set = black_box(&dense);
                for &number in numbers {
                    sum = sum.wrapping_add(set.contains(number) as usize);
                }
            }
            sum
        });
        report("collect", size, count * 2, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                let set: FixedBitSet = black_box(numbers).iter().copied().collect();
                sum = sum.wrapping_add(black_box(&set).len());
            }
            sum
        });
        report("clone", size, words, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add(black_box(&black_box(&sparse).clone()).len());
            }
            sum
        });
        report("insert_range, remove_range", size, words, |rounds| {
            let mut set = sparse.clone();
            for _ in 0..rounds {
                set.insert_range(black_box(7..size - 9));
                set.remove_range(black_box(5..size - 3));
            }
            black_box(&set).len()
        });
        report("count_ones(..)", size, words, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add(black_box(&dense).count_ones(..));
            }
            sum
        });
        report("union_with", size, words, |rounds| {
            let mut set = sparse.clone();
            for _ in 0..rounds {
                black_box(&mut set).union_with(black_box(&dense));
            }
            black_box(&set).len()
        });
        report("intersect_with", size, words, |rounds| {
            let mut set = sparse.clone();
            for _ in 0..rounds {
                black_box(&mut set).intersect_with(black_box(&dense));
            }
            black_box(&set).len()
        });
        report("union_count", size, words, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add(black_box(&sparse).union_count(black_box(&dense)));
            }
            sum
        });
        report("is_subset, true", size, words, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add(black_box(&sparse).is_subset(black_box(&sparse)) as usize);
            }
            sum
        });
        report("is_clear, true", size, words, |rounds| {
            let empty = FixedBitSet::with_capacity(size);
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add(black_box(&empty).is_clear() as usize);
            }
            sum
        });
        report("==, true", size, words, |rounds| {
            let other = sparse.clone();
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add((black_box(&sparse) == black_box(&other)) as usize);
            }
            sum
        });
        report("ones, one in 16", size, count, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                for number in black_box(&sparse).ones() {
                    sum = sum.wrapping_add(number);
                }
            }
            sum
        });
        report("ones, two in 3", size, size / 2, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                for number in black_box(&dense).ones() {
                    sum = sum.wrapping_add(number);
                }
            }
            sum
        });
        report("zeroes, one in 3", size, size / 2, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                for number in black_box(&dense).zeroes() {
                    sum = sum.wrapping_add(number);
                }
            }
            sum
        });
        report("intersection", size, count * 2, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                for number in black_box(&sparse).intersection(black_box(&dense)) {
                    sum = sum.wrapping_add(number);
                }
            }
            sum
        });
        println!();
    }
}
