---
name: crc-rattle
description: "Use crc-rattle, proved cyclic redundancy checks for Rattle. Use when Rattle code (.rt files) computes or checks a CRC of any kind, such as CRC-8, CRC-16, Modbus, X.25, CRC-32, CRC-32C or CRC-64, when porting Rust code that uses the `crc` or `crc-catalog` crate, or when a proof has to say what a checksum is."
license: GPL-3.0-only
---

# crc-rattle

CRCs of 1 to 128 bits, for any algorithm, with the 113 of the usual catalog. Its contracts are proved, so your own
proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `crc-rattle`. If there is none, clone `https://github.com/jiayaoqijia/crc-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "crc_rattle")
   local_path_override(module_name = "crc_rattle", path = "../crc-rattle")
   ```

3. Add `"@crc_rattle//crc"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`, and set
   `const_eval = True` on the target. Without it, the build refuses `&CRC_32_ISCSI` with a message about codegen
   interfaces.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use crc::{Algorithm, Crc, NoTable, Table, CRC_16_IBM_SDLC, CRC_32_ISCSI};
use std::sync::LazyLock;

let crc = Crc::<u32>::new(&CRC_32_ISCSI);               // makes a table of 256 entries
let sum = crc.checksum(b"123456789");                   // 0xe3069283

let mut digest = crc.digest();                          // the same in pieces
digest.update(b"1234");
digest.update(b"56789");
let sum = digest.finalize();

let fast = Crc::<u32, Table<16>>::new(&CRC_32_ISCSI);   // 16 tables, for long messages

const X25: Crc<u16, NoTable> = Crc::<u16, NoTable>::new(&CRC_16_IBM_SDLC);              // no table, in a constant
static CASTAGNOLI: LazyLock<Crc<u32>> = LazyLock::new(|| Crc::<u32>::new(&CRC_32_ISCSI));
```

- **`new` is a `const fn` only for `NoTable`.** Make the others once, where the program starts or in a `LazyLock`, and
  not for each message.
- **An algorithm of your own** is an `Algorithm` in a `static` or a constant. No function reads `check` and `residue`,
  so they can be 0.
- **`poly` has no highest term**, and isn't in reverse order. A generator that is given in reverse, such as
  `0xedb88320`, has to be turned around first: `0x04c11db7`.
- **The type has to have room for the width.** `CRC_16_...` is for `u16` and `CRC_24_...` for `u32`.
- **To find an algorithm**, look for the CRC of `123456789` among the `check` values in
  [`crc/src/algorithm.rt`](../../crc/src/algorithm.rt). "CRC-32" without more is `CRC_32_ISO_HDLC`, CRC-32C is
  `CRC_32_ISCSI`, and there are many kinds of "CRC-16".
- **It isn't for security.** Anybody can change a message without changing its CRC.

## Prove with it

`Rattle.crc.specs` has the definitions, on lists of bytes. `numbers value algorithm` turns an `Algorithm` into the
parameters that they take. For `u8` to `u128`, `value` is `λ word. word`.

| Word | Meaning |
|:--|:--|
| `crc alg bytes` | The CRC of the bytes |
| `crc_from alg initial bytes` | The same from another start |
| `begun alg initial`, `continued it bytes` | What a `Digest` holds at the start, and after more bytes |
| `it.algorithm`, `it.register` | What is in it |
| `shown alg register` | What `finalize` gives |
| `Fits bits alg` | The width is from 1 to `bits`. `new` asks for this |

| After | The fact is |
|:--|:--|
| `Crc::new(a)` | `result.algorithm ≡ a` |
| `crc.checksum(bytes)` | `result ≡ crc (numbers (λ word. word) crc.now.algorithm.now) bytes.now` |
| `crc.digest()` | `result ≡ begun alg alg.init`, with `alg` as in the line before |
| `digest.update(bytes)` | `self.new ≡ continued self.old bytes.now` |
| `digest.finalize()` | `result ≡ shown self.algorithm self.register` |

The default tactic proves `Fits` for an algorithm that is a constant. For one that comes in as an argument, ask for it
in a `requires`, or take a `&Crc` instead, which has it already.

`Rattle.crc.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `begun-continued alg initial xs ys` | Two pieces give the CRC of `xs ++ ys` |
| `in_pieces alg initial pieces` | The same for a list of pieces |
| `continued-continued it xs ys small` | Two updates are one with `xs ++ ys`, if the register has less than `width` bits |
| `codeword alg register small` | After a register's own CRC, `residue_of alg` is shown |
| `Division.fed-lt` | A register stays below `2 ^ width` |
| `Quotient.divides`, `Quotient.only_remainder` | `remainder` is the remainder, and the only one |

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) goes from the calls of a `Digest` to `begun-continued`.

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
