# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each method does to the list of bits what its contract says.** This holds for every length and every sequence of
calls. The contracts are in [`fixedbitset/src`](fixedbitset/src), and the definitions that they use in
[`fixedbitset/specs`](fixedbitset/specs). `Lib.antt` there speaks of sets only. `Words.antt` says which word and which
bit a number has, and you need it only for `as_slice`, `with_capacity_and_blocks`, `<` and `hash`.

**They end, and panic only where the contract says so.** `extend`, `collect` and `with_capacity_and_blocks` are left
out of the first, because the iterator that you give them may not end. Running out of memory isn't a panic, and ends
the program.

**Two facts always hold between calls**: there are just as many words as the length needs, and the bits past the length
are 0. They are invariants of the type, so each method has to show that it leaves them true.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate calls foreign code, and none here has `unsafe` code. None sets `proved = False`, lists modules as `unproved`
  or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| What does `Debug` print? | A test. The contracts of `Display` and `Binary` say what they print, but without the `0b` of `{:#}` |
| Which numbers does `Extend::extend` add? | Only that some were added, since the trait leaves no room for more. The method `extend` of the set itself says which, and a plain call takes that one |
| Does it behave as the Rust crate does? | 200,000 cases give the same answers and leave the same sets. None of them panics. The contracts say nothing of the crate |
| Can a program run out of memory? | Nothing. It ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was of a fresh clone, but with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
