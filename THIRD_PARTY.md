# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `crc`

Copyright (c) 2017 crc-rs Developers, under the [MIT](licenses/crc/LICENSE-MIT) or
[Apache-2.0](licenses/crc/LICENSE-APACHE) license, as you choose. Its source is at
[mrhooray/crc-rs](https://github.com/mrhooray/crc-rs).

| Files | Follow |
|:--|:--|
| `crc/src/lib.rt`, `crc/src/implementation.rt` | The interface of version 3.4.0, in its `src`: the names, the signatures and what each function does. Its method too: how a register lies in a word, one table, and 16 tables |
| `crc/src/width.rt` | Written for this port, as is the generic code |

Its README has the custom algorithm in `example/src/main.rt`. `tests/oracle` and `bench/rust` depend on the crate, and
`cargo` downloads it. No copy of it is in this repository.

## The catalog

`crc/src/algorithm.rt` is generated from `src/algorithm.rs` of the Rust crate
[`crc-catalog`](https://github.com/akhilles/crc-catalog) 2.5.0, copyright (c) 2019 Akhil Velagapudi, under the
[MIT](licenses/crc-catalog/LICENSE-MIT) or [Apache-2.0](licenses/crc-catalog/LICENSE-APACHE) license, as you choose. The
names, the values and the links are the same.

That crate takes them from the [Catalogue of parametrised CRC
algorithms](https://reveng.sourceforge.io/crc-catalogue/all.htm) by Greg Cook. An [open
question](https://github.com/akhilles/crc-catalog/issues/11) there asks on what terms the crate uses the catalogue. It
had no answer on 21 December 2026.

## crc32fast-rattle

`crc/specs/Lemmas/Register.antt` starts from `crc32fast/specs/Lemmas.antt` of
[crc32fast-rattle](https://github.com/jiayaoqijia/crc32fast-rattle), as commit
`4712b4990c027b1213c249c1908061274d2d80c1` left it: the register after a bit, a byte and several bytes, now for any
width and generator. The proof for 16 bytes at a time in `crc/proofs/Lib.antt` follows its proof for the same step. It is
under the GPL-3.0 like the rest.

## The definition

`crc/specs/Crc.antt` was written for this port. It copies no text from elsewhere. The meaning of the parameters is that
of the catalogue.

## CRCs elsewhere in Rattle

The [README](README.md) names other projects that have them. Nothing here comes from them but what is listed above.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
