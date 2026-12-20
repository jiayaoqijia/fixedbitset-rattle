<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">fixedbitset-rattle</h1>

<p align="center">
  <strong>A set of small numbers, kept as one bit each, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/petgraph/fixedbitset"><code>fixedbitset</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20fixedbitset%200.5.9-200%2C000%20cases-blue" alt="tested against fixedbitset 0.5.9: 200,000 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/petgraph/fixedbitset"><img src="https://img.shields.io/badge/port%20of-fixedbitset-dea584?logo=rust&amp;logoColor=white" alt="port of: fixedbitset" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

A `FixedBitSet` has room for the numbers below a length that you choose, and takes one bit for each. So it is small,
and it joins two sets 64 numbers at a time. It is a good fit for the nodes of a graph that a search has seen, or for
the seats that are taken.

```rust
use fixedbitset::FixedBitSet;

let mut taken = FixedBitSet::with_capacity(100);
taken.insert_range(..64);
taken.remove(3);
assert!(taken.contains(63) && !taken.contains(64) && !taken.contains(1_000));
assert!(taken.zeroes().next() == Some(3));

let evening: FixedBitSet = [3, 12, 70].into_iter().collect();
assert!(taken.intersection(&evening).collect::<Vec<usize>>() == [12]);
taken.union_with(&evening);
assert!(taken.count_ones(..) == 65 && taken.maximum() == Some(70));
```

| Claim | Basis |
|:--|:--|
| Each method does what its contract says, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It gives the same results as the Rust crate, in 200,000 cases | **Tested** |
| It is faster than the Rust crate in more than half of the benchmarks, and takes two and a half times as long in the worst one | **Measured**, on one machine |

**Related work.**
[rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/bitset), by
another author, has a `BitSet` with loops over vectors of four words. Its contracts say that a change keeps the size
of the set. The ones here also say which numbers are in it afterwards.

## Features

- **Proved bit by bit**: the code works on words of 64 bits, and the contracts speak of single numbers.
- **All numbers and all lengths**: what happens to an index past the end, and to two sets of different lengths, is in
  the contracts too.
- **No panic that the contract doesn't name.** `contains` and `set[bit]` never panic.
- **Iterators** over a set, over what isn't in it, and over the union, the intersection and the differences of two.
- **The methods of the Rust crate**, without [a few of them](#what-is-missing), and no `unsafe`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/fixedbitset-rattle.git
cd fixedbitset-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/crate.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/crate.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "fixedbitset_rattle")
local_path_override(module_name = "fixedbitset_rattle", path = "../fixedbitset-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@fixedbitset_rattle//fixedbitset",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a set as the
list of its bits, with the one of 0 first. This one, from [`fixedbitset/src/lib.rt`](fixedbitset/src/lib.rt), is
typical:

```rust
pub fn union_with(&mut self, other: &FixedBitSet)
    ensures { self.new ≡ specs.union self.old other.now }
```

and [`fixedbitset/specs/Lib.antt`](fixedbitset/specs/Lib.antt) says what a union is:

```antt
-- As long as the longer one.
union : List Bool → List Bool → List Bool
union [] ys = ys
union (x ∷ xs) [] = x ∷ xs
union (x ∷ xs) (y ∷ ys) = (x || y) ∷ union xs ys
```

```mermaid
flowchart LR
    src["<b>fixedbitset/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>fixedbitset/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>fixedbitset/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

- **What each method gives and leaves.** `insert(bit)` leaves `set self.old bit true`, so no other number changes.
  `toggle_range(a..b)` flips the bits from `a` to before `b`, and no others.
- **What the counts and questions mean.** `count_ones(range)` is the number of set bits in the range, `is_subset` says
  whether the first set has nothing that the other hasn't, and `minimum` gives the first number in the set.
- **What the iterators give**: each number once and in rising order. All but `zeroes` can be read from the back as
  well. `union` and `symmetric_difference` give the numbers of the first set and then those of the other, as in the
  Rust crate.
- **Sets of different lengths.** `union_with` makes room for the longer one, and `intersect_with` and
  `difference_with` keep the length.
- **When it may panic.** `insert`, `remove`, `put`, `toggle`, `set` and `copy_bit` do so only for a number that there
  is no room for, and the methods on ranges only for a range that doesn't fit. `grow_and_insert` does so only for
  `usize::MAX`.
- **`==`, `<` and `hash` agree.** Two sets are equal if they are as long and have the same numbers.
- **Memory safety, and that every call ends.** `extend`, `collect` and `with_capacity_and_blocks` end if the iterator
  that you give them does, and that isn't proved.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`fixedbitset/src`](fixedbitset/src), and the definitions in
  [`fixedbitset/specs`](fixedbitset/specs).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

[RustSec](https://rustsec.org) lists no advisory for `fixedbitset`. The crate's own notes name undefined behaviour in
`IntoOnes`, which [version 0.5.4](https://github.com/petgraph/fixedbitset/pull/112) fixed, an overflow in
`grow_and_insert`, which [0.5.8](https://github.com/petgraph/fixedbitset/pull/142) fixed, and a wrong
`difference_count` for a first set that is longer, which [0.5.8](https://github.com/petgraph/fixedbitset/pull/131)
fixed too. Here the build refuses each of these kinds of bug.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 998 | 503 | 3,976 |

That is about four lines of proof for each line of code. Most of them go from words to bits: that a loop which
joins 64 bits in each turn does to each bit what the contract says, and that a mask picks the right ones at both ends
of a range. A reader can skip them, since the build checks them. The contracts have to be read.

## Design

A set is a `Vec` of words and a length. Two facts hold between any two calls, and each method has to leave them as
they were: there are just enough words, and the bits past the length are 0. So counting, comparing and joining can
work on whole words.

`count_ones(5..200)` masks the first and the last word, and counts the ones between as they are:

```mermaid
flowchart LR
    a["word 0<br/>from bit 5 on"] --> sum(("sum"))
    b["words 1 and 2<br/>all 64 bits"] --> sum
    c["word 3<br/>bits 0 to 7"] --> sum
    classDef part fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef whole fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class a,c part
    class b whole
```

The iterators keep a copy of the first word and of the last, and take one bit out at a time. So they skip 64 numbers at
once where the set has none.

## API

| Part | Available |
|:--|:--|
| Create | `new`, `with_capacity`, `with_capacity_and_blocks`, `FromIterator`, `Default`, `Clone` |
| Size | `len`, `is_empty`, `grow` |
| One number | `contains`, `set[bit]`, `insert`, `grow_and_insert`, `remove`, `put`, `set`, `toggle`, `copy_bit`, `Extend` |
| All of them | `clear`, `is_clear`, `is_full`, `minimum`, `maximum`, `as_slice` |
| A range | `count_ones`, `count_zeroes`, `insert_range`, `remove_range`, `toggle_range`, `set_range`, `contains_all_in_range`, `contains_any_in_range` |
| Iterate | `ones`, `into_ones`, `zeroes`, `union`, `intersection`, `difference`, `symmetric_difference` |
| Change by another set | `union_with`, `intersect_with`, `difference_with`, `symmetric_difference_with`, `&=`, `\|=`, `^=` |
| Ask about two | `union_count`, `intersection_count`, `difference_count`, `symmetric_difference_count`, `is_disjoint`, `is_subset`, `is_superset` |
| Make a third | `&a & &b`, `&a \| &b`, `&a ^ &b` |
| Compare and show | `==`, `<`, `Ord`, `Hash`, `Debug`, `Display`, `Binary` |

### What is missing

- `as_mut_slice`, and the `unsafe` functions whose names end in `_unchecked`.
- An upper bound in the `size_hint` of the iterators, and `Ones::last_positive_bit_and_unset`.
- `IndexRange`. The methods on ranges take `RangeBounds` of the standard library, so `3..=7` works too.
- The optional feature `serde`, and a `no_std` build.

Three things differ:

- **`with_capacity_and_blocks` clears the bits past the length.** The documentation of the Rust crate says that blocks
  are "truncated to the capacity", and this is what happens here. Version 0.5.9 drops whole blocks, but keeps the bits
  past the length in the last one. With 4 bits from the block `0xff`, its `ones` gives 0 to 7, and the set isn't equal
  to the one from `0x0f`.
- **`Debug` shows the bits**, as `Display` does. In the Rust crate it shows an address, a capacity and the length.
- **The hash is another one.** Both hash the length and then the blocks, but the crate's blocks are as wide as the
  vectors of the processor that it was compiled for.

## Use it with an AI model

[`skills/fixedbitset-rattle`](skills/fixedbitset-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each method
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/fixedbitset-rattle
/plugin install fixedbitset-rattle@fixedbitset-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/fixedbitset-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep the free ports in a FixedBitSet, and prove that a port is never given out twice.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`fixedbitset/src`](fixedbitset/src) | The code, with its contracts |
| [`fixedbitset/specs`](fixedbitset/specs) | The words that the contracts use |
| [`fixedbitset/lemmas`](fixedbitset/lemmas) | Facts about sets that your own proofs can use |
| [`fixedbitset/proofs`](fixedbitset/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proofs, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 200,000 random calls on sets of up to 400 numbers, often with a length at the edge of a
word. After each it compares the answer, the length and all numbers in the set with those of the Rust crate 0.5.9. The
calls cover every method in the table above but `Default`, `Hash` and `Debug`, which have a small test of their own.
Iterators with two ends are read from both in turn. No call in these runs panics, and no block has bits past the
length, where the two differ. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-one planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a set has one word too few when its length isn't a multiple of 64
- `grow` keeps the old length, or also shrinks, and `grow_and_insert` makes room for one number too few
- `contains` doesn't find the last number, and `put` looks after it has set the bit
- `set` allows the number just past the end
- `remove` clears the other bits of the word, and `toggle` only adds
- `copy_bit` reads the bit that it should write, and `clear` leaves the first word
- `count_zeroes` counts outside its range, and `count_ones` counts the bits of the first word before its range
- `union_with` doesn't grow, `intersect_with` keeps what the other set has no word for, and `is_subset` doesn't look
  there
- a change of a range also changes the rest of its last word
- `is_disjoint` doesn't look at the last words, and `contains_any_in_range` leaves out a word
- `ones` takes the wrong bit out of its word, or looks at the wrong end from the back, and `zeroes` goes past the end
- `union` and `symmetric_difference` give the numbers of one side twice, and none of the other
- `with_capacity_and_blocks` keeps bits past the length, as the Rust crate does, or takes a block too many
- `==` and `hash` don't see the length, and the order doesn't start with it
- `Display` shows 0 for 1 and 1 for 0, and `&` makes a set as long as the longer one

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

Nanoseconds for a set with room for 1,024 and for 65,536 numbers. The lower the better. `Rust` is `fixedbitset` 0.5.9,
compiled by rustc 1.97 with LTO. The last column of each half is the same for a processor with AVX2, which a Rattle
program always needs, and for which the crate has code of its own.

| | 1,024 numbers | Rust | Rust, AVX2 | 65,536 | Rust | Rust, AVX2 |
|:--|--:|--:|--:|--:|--:|--:|
| `insert` each | 97.9 | 93.0 | **90.3** | 6,182 | 5,203 | **5,201** |
| `put` each | **98.0** | 132.1 | 99.8 | 6,181 | 7,719 | **5,835** |
| `contains` each | **72.6** | 76.1 | 75.9 | 4,630 | **4,251** | 4,253 |
| `collect` them | 177.1 | 225.8 | **153.6** | **5,670** | 5,865 | 6,283 |
| `clone` | **18.4** | 26.0 | 29.9 | **133.4** | 147.4 | 189.5 |
| `insert_range`, then `remove_range` | **17.4** | 54.7 | 67.2 | **541.8** | 3,115 | 3,883 |
| `count_ones(..)` | 13.4 | 18.9 | **10.3** | **284.3** | 950.5 | 293.3 |
| `union_with` | 14.6 | 9.7 | **7.5** | **148.6** | 392.5 | 200.9 |
| `intersect_with` | 16.9 | 8.4 | **6.8** | **149.6** | 392.7 | 205.8 |
| `union_count` | **10.3** | 22.3 | 12.4 | 353.4 | 1,051 | **329.0** |
| `is_subset`, true | **6.3** | 12.7 | 8.6 | 252.2 | 455.4 | **208.7** |
| `is_clear`, true | 6.5 | 8.9 | **6.0** | 240.3 | 443.6 | **203.7** |
| `==`, true | 11.4 | 16.5 | **10.9** | **218.3** | 785.1 | 407.6 |
| `ones`, one in 16 set | **49.2** | 68.4 | 65.2 | **3,629** | 4,734 | 7,047 |
| `ones`, two in three set | **565.3** | 787.3 | 813.4 | **39,403** | 52,311 | 55,647 |
| `zeroes`, one in three not set | 451.6 | **438.5** | 504.8 | **36,179** | 38,491 | 36,215 |
| `intersection` | **152.3** | 178.3 | 193.6 | **10,387** | 18,035 | 29,118 |

These are the best of 56 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little. The
first four rows are about one number in 16, in no order. The clearest gain is in the changes of whole ranges. It is
slower in `union_with` and `intersect_with` on small sets: at 1,024 numbers they take two to two and a half times as
long as the crate's code for AVX2, or 7 to 10 ns more. At 128 and at 65,536 numbers they don't. `bazel run //bench`
also times 128 numbers, and `RUSTFLAGS="-C target-feature=+avx2" cargo run --release` in `bench/rust` times the same
source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use it there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //fixedbitset:fixedbitset.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/fixedbitset-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

fixedbitset-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`fixedbitset`](https://github.com/petgraph/fixedbitset) by bluss and its contributors,
copyright (c) 2015-2017, which is under the [MIT](licenses/fixedbitset/LICENSE-MIT) or
[Apache-2.0](licenses/fixedbitset/LICENSE-APACHE) license. Its authors have no part in this port.

[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
