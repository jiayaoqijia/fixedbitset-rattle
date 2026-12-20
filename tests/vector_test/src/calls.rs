// Copyright 2026 The fixedbitset-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The calls that tests/oracle makes on the Rust crate's set and vector_test on this one, so that both run the same
// source. Each gives its answer as numbers.

use fixedbitset::FixedBitSet;

// A set with room for `len` numbers, with those in it.
fn set_of(len: usize, numbers: &[usize]) -> FixedBitSet {
    let mut set = FixedBitSet::with_capacity(len);
    for &number in numbers {
        set.insert(number);
    }
    set
}

// The length, and then the numbers in the set.
pub fn held(set: &FixedBitSet) -> Vec<usize> {
    let mut all = vec![set.len()];
    for number in 0..set.len() {
        if set.contains(number) {
            all.push(number);
        }
    }
    all
}

// From both ends, as the bits of `turns` say, until the iterator is at its end.
fn from_both_ends<I: DoubleEndedIterator<Item = usize>>(mut left: I, turns: usize) -> Vec<usize> {
    let mut all = Vec::new();
    let mut turn = 0;
    loop {
        let next = if turns >> (turn % 8) & 1 == 0 { left.next() } else { left.next_back() };
        match next {
            Some(number) => all.push(number),
            None => break,
        }
        turn += 1;
    }
    assert!(left.next().is_none() && left.next_back().is_none());
    all
}

fn bytes(text: String) -> Vec<usize> {
    text.bytes().map(|b| b as usize).collect()
}

fn maybe(number: Option<usize>) -> Vec<usize> {
    number.into_iter().collect()
}

// `a`, `b` and `numbers` are what the call takes. For a call on two sets, the other has the length `a`, and
// `numbers` in it. `None` is for a name that isn't known.
pub fn call(set: &mut FixedBitSet, name: &str, a: usize, b: usize, numbers: &[usize]) -> Option<Vec<usize>> {
    let mut answer = Vec::new();
    match name {
        "new" => *set = FixedBitSet::new(),
        "with_capacity" => *set = FixedBitSet::with_capacity(a),
        "with_capacity_and_blocks" => *set = FixedBitSet::with_capacity_and_blocks(a, numbers.to_vec()),
        "from_iter" => *set = numbers.iter().copied().collect(),
        "extend" => set.extend(numbers.iter().copied()),
        "grow" => set.grow(a),
        "grow_and_insert" => set.grow_and_insert(a),
        "insert" => set.insert(a),
        "remove" => set.remove(a),
        "put" => answer.push(set.put(a) as usize),
        "toggle" => set.toggle(a),
        "set" => set.set(a, b == 1),
        "copy_bit" => set.copy_bit(a, b),
        "clear" => set.clear(),
        "contains" => answer.extend([set.contains(a) as usize, set[a] as usize]),
        "insert_range" => set.insert_range(a..b),
        "remove_range" => set.remove_range(a..b),
        "toggle_range" => set.toggle_range(a..b),
        "set_range" => set.set_range(a..b, numbers[0] == 1),
        "ask_range" => {
            answer.extend([set.count_ones(a..b), set.count_zeroes(a..b)]);
            answer.push(set.contains_all_in_range(a..b) as usize);
            answer.push(set.contains_any_in_range(a..b) as usize);
            answer.extend([set.count_ones(..), set.count_ones(a..), set.count_ones(..b)]);
            answer.extend([set.count_zeroes(..), set.count_zeroes(a..), set.count_zeroes(..b)]);
        }
        "ask" => {
            answer.extend([set.len(), set.is_empty() as usize, set.is_clear() as usize, set.is_full() as usize]);
            answer.extend(maybe(set.minimum()));
            answer.extend(maybe(set.maximum()));
        }
        "as_slice" => answer.extend_from_slice(set.as_slice()),
        "ones" => answer = from_both_ends(set.ones(), a),
        "into_ones" => answer = from_both_ends(set.clone().into_ones(), a),
        "zeroes" => answer = set.zeroes().collect(),
        "shown" => answer = bytes(format!("{set} {set:b} {set:#b}")),

        "compare" => {
            let other = set_of(a, numbers);
            answer.extend([(*set == other) as usize, (*set < other) as usize, (*set >= other) as usize]);
            answer.push(((*set).cmp(&other) as i32 + 1) as usize);
            answer.push((*set == set.clone()) as usize);
            answer.extend([set.is_disjoint(&other), set.is_subset(&other), set.is_superset(&other)].map(|b| b as usize));
            answer.extend([set.union_count(&other), set.intersection_count(&other)]);
            answer.extend([set.difference_count(&other), set.symmetric_difference_count(&other)]);
        }
        "union_with" => set.union_with(&set_of(a, numbers)),
        "intersect_with" => set.intersect_with(&set_of(a, numbers)),
        "difference_with" => set.difference_with(&set_of(a, numbers)),
        "symmetric_difference_with" => set.symmetric_difference_with(&set_of(a, numbers)),
        "and_assign" if b == 0 => *set &= set_of(a, numbers),
        "and_assign" => *set &= &set_of(a, numbers),
        "or_assign" if b == 0 => *set |= set_of(a, numbers),
        "or_assign" => *set |= &set_of(a, numbers),
        "xor_assign" if b == 0 => *set ^= set_of(a, numbers),
        "xor_assign" => *set ^= &set_of(a, numbers),
        "and" => answer = held(&(&*set & &set_of(a, numbers))),
        "or" => answer = held(&(&*set | &set_of(a, numbers))),
        "xor" => answer = held(&(&*set ^ &set_of(a, numbers))),
        "union" => answer = from_both_ends(set.union(&set_of(a, numbers)), b),
        "intersection" => answer = from_both_ends(set.intersection(&set_of(a, numbers)), b),
        "difference" => answer = from_both_ends(set.difference(&set_of(a, numbers)), b),
        "symmetric_difference" => answer = from_both_ends(set.symmetric_difference(&set_of(a, numbers)), b),
        _ => return None,
    }
    Some(answer)
}
