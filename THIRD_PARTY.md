# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `fixedbitset`

Copyright (c) 2015-2017, by bluss and the crate's contributors, under the [MIT](licenses/fixedbitset/LICENSE-MIT) or
[Apache-2.0](licenses/fixedbitset/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `fixedbitset/src` | The interface of version 0.5.9, in its `src`: the names, the signatures and what each method does |

The code inside is new. The crate keeps raw memory and works on vectors of the processor, and this one keeps a `Vec` of
words, with loops that the compiler turns into such vectors.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
