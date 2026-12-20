---
name: fixedbitset-rattle
description: "Use fixedbitset-rattle, a proved `FixedBitSet` for Rattle: a set of small numbers kept as one bit each, with unions, intersections, ranges and iterators. Use when Rattle code (.rt files) needs a set of indices, flags for numbered things or a fast union of sets, when porting Rust code that uses the `fixedbitset` crate, or when a proof has to say what such a set holds."
license: GPL-3.0-only
---

# fixedbitset-rattle

A `FixedBitSet` holds numbers below a length, and takes one bit for each number that there is room for. Its contracts
are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `fixedbitset-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/fixedbitset-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "fixedbitset_rattle")
   local_path_override(module_name = "fixedbitset_rattle", path = "../fixedbitset-rattle")
   ```

3. Add `"@fixedbitset_rattle//fixedbitset"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proofs. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use fixedbitset::FixedBitSet;

let mut seen = FixedBitSet::with_capacity(100);   // room for 0 to 99, and none of them is in it
seen.insert(7);                                   // panics from 100 on
seen.grow_and_insert(130);                        // makes room first, so now for 0 to 130
let before = seen.put(7);                         // true: it was in the set
let inside = seen.contains(1_000);                // false: it never panics
seen.insert_range(10..20);                        // also .., ..20 and 10..=19; panics past the end
let many = seen.count_ones(..);                   // 12
let free = seen.zeroes().next();                  // Some(0)

let other: FixedBitSet = [7, 11, 200].into_iter().collect();
seen.union_with(&other);                          // makes room for the longer one
let both = &seen & &other;                        // a new set, as long as the shorter one
for number in seen.ones() { }                     // in rising order, and .rev() goes down
```

- **`len()` is how many numbers there is room for**, and `count_ones(..)` how many are in the set. In the same way
  `is_empty` means no room, and `is_clear` that none is in the set.
- **It panics for a number without room** in `insert`, `remove`, `put`, `toggle`, `set` and in `copy_bit` for its
  target. Ask `bit < set.len()` first, or use `grow_and_insert`.
- **`==` sees the length too.** Two sets with the same numbers and room for 10 and for 20 aren't equal.
- **`union` and `symmetric_difference` aren't in rising order.** They give the numbers of the first set, and then
  those that only the other has. `union_with` and then `ones` gives them in order.
- **Missing**: `as_mut_slice`, the functions whose names end in `_unchecked`, and `serde`.
- **`with_capacity_and_blocks` clears the bits past the length**, and version 0.5.9 of the Rust crate keeps some of
  them.

## Prove with it

A contract sees a set as a `List Bool`: the list of its bits, with the one of 0 first, and as long as `len()`. The
words are in [`fixedbitset/specs/Lib.antt`](../../fixedbitset/specs/Lib.antt). To use them, write
`pub use Rattle.fixedbitset.specs as bits` in your own `specs/Lib.antt`, and then `specs.bits.has` in a contract.

| Word | Meaning |
|:--|:--|
| `has bits i` | Whether `i` is in the set, and `false` past the end |
| `ones bits`, `zeroes bits` | The numbers in the set, and those that aren't, as a list in rising order |
| `first list`, `last list` | The first and the last of them, as an `Option` |
| `union`, `intersection`, `difference`, `symmetric_difference` | Of two sets, in the lengths that the methods give |

| Call | What it ensures |
|:--|:--|
| `insert(i)` | `self.new ≡ set self.old i true`, and `i < length self.old` |
| `contains(i)` | `result ≡ has self.now i` |
| `grow(n)` | `self.new ≡ grown n self.old`, which adds `false`s at the end |
| `count_ones(a..b)` | `result ≡ length (ones_between self.now a b)` |
| `minimum()` | `result ≡ first (ones self.now)` |
| `union_with(other)` | `self.new ≡ union self.old other.now` |
| `a.is_subset(&b)` | `result ≡ eqb (length (ones (difference a.now b.now))) 0` |

The default tactic proves a contract that only puts these together, such as this one:

```rattle
/// The first day on which both are free. The days of each are those on which they are free.
#[total]
pub fn first_common_day(one: &FixedBitSet, other: &FixedBitSet) -> Option<usize>
    ensures { result ≡ specs.bits.first (specs.bits.ones (specs.bits.common one.now other.now)) }
{
    (one & other).minimum()
}
```

To say what the first number of `ones` or `zeroes` means, use `is_first` from
`Rattle.fixedbitset.specs.Lemmas.Finding`. It gives that the number is in range, that it passes, and that none before
it does. In [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) it shows that `book` takes the first free seat:

```antt
free : (taken : List Bool) (seat : ℕ) (left : List ℕ) → zeroes taken ≡ seat ∷ left → is_first_free seat taken
free taken seat left is =
    let (_, inside, here, before) = is_first (λ i. not (has taken i)) 0 (length taken) seat (ap first is) in
    (omega only (inside), was_not (has taken seat) here, λ i early. was (has taken i) (before i omega early))
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
