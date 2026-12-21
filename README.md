<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">crc-rattle</h1>

<p align="center">
  <strong>Cyclic redundancy checks of up to 128 bits, proved from their definition</strong>
  <br />
  The Rust crate <a href="https://github.com/mrhooray/crc-rs"><code>crc</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20crc%203.4.0-288%2C351%20comparisons-blue" alt="tested against crc 3.4.0: 288,351 comparisons" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/mrhooray/crc-rs"><img src="https://img.shields.io/badge/port%20of-crc-dea584?logo=rust&amp;logoColor=white" alt="port of: crc" /></a>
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
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody
> has audited this code. A CRC finds errors that happen by chance. It doesn't stop anybody who changes a message on
> purpose.
>
> Every result is proved to be the CRC as it is defined. That it is also what the Rust crate gives is only tested. A
> `Crc` with tables can't be made in a constant here, as it can be there: see [what is missing](#what-is-missing).

A cyclic redundancy check (CRC) reads a message as one long polynomial over single bits, divides it by a fixed one, and
gives the remainder. Networks, disks, archives and memory cards use many different ones. They differ in their width,
the generator that they divide by, the start value and the order of the bits. This library computes all of them up to
128 bits. Its proofs start from the long division, and hold for every algorithm, every message and every way to cut a
message into pieces.

```rust
use crc::{Crc, CRC_32_ISCSI};

let castagnoli = Crc::<u32>::new(&CRC_32_ISCSI);
assert!(castagnoli.checksum(b"123456789") == 0xe3069283);

let mut digest = castagnoli.digest();
digest.update(b"1234");
digest.update(b"56789");
assert!(digest.finalize() == 0xe3069283);
```

| Claim | Basis |
|:--|:--|
| `checksum` gives exactly the CRC of the definition, for every message and every algorithm whose width is from 1 to the number of bits of its type. A `Digest` gives the same however the message is cut. Nothing reads or writes memory that it shouldn't | **Proved** |
| For each of the 113 algorithms of the catalog, `check` and `residue` are what the definition gives | **Proved** |
| It gives the same results as the Rust crate, in 288,351 comparisons | **Tested** |
| With 16 tables, a message of 16 KiB takes between 78 and 100 percent of the time of the Rust crate. Without a table, most take longer | **Measured**, on one machine |

**Related work.** Others have CRCs in Rattle too:

- [crc32fast-rattle](https://github.com/jiayaoqijia/crc32fast-rattle) computes one of them, CRC-32, and can also join
  the checksums of two parts without their bytes. Some lemmas here come from it.
- [image-rt/rattle-png](https://github.com/image-rt/rattle-png/tree/18bd7f3ba49237cba321488bda189e415152f185) has a
  proved CRC-32 for its PNG files.
- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36) has
  the crates `crc32`, `crc32c` and `crc64`, proved against the steps for single bits, each with its own generators.

This one has the interface of the Rust crate and takes the algorithm as a value.

## Features

- **Proved from the division.** The definition doesn't mention tables, or a register that is shifted.
- **Any algorithm**: widths from 1 to 128 bits, any generator, and each order of the bits for the input and the output.
- **The whole catalog** of the Rust crate, with the same names. The proof checker works out the check value and the
  residue of each entry.
- **Three ways to compute**, as in the Rust crate: `NoTable`, `Table<1>` for a byte at a time, and `Table<16>` for 16.
- **Messages in pieces**, with `Digest`, and with a start value of your own.
- **One proof for all types.** The code is generic over `u8` to `u128`, and so are its contracts.
- **Proved laws for callers**, such as that a message and its own CRC always leave the residue.

## Which of them are in Linux

The kernel's folder [`lib/crc`](https://github.com/torvalds/linux/tree/v6.18/lib/crc) was read at version 6.18, for the
generators and the orders of the bits. Its functions take the start value from the caller and leave out the last step.
Its code wasn't run beside this library.

| Kernel | Here |
|:--|:--|
| `crc7_be` | `CRC_7_MMC`. The kernel keeps the result one bit further left |
| `crc8` | The driver brings the generator, so it depends |
| `crc16` | `CRC_16_ARC` |
| `crc_ccitt` | `CRC_16_KERMIT` if it starts with 0 |
| `crc_itu_t` | `CRC_16_XMODEM` if it starts with 0 |
| `crc_t10dif` | `CRC_16_T10_DIF` |
| `crc32_le`, `crc32_be` | `CRC_32_ISO_HDLC` if both ends are inverted, and `CRC_32_MPEG_2` if it starts with all ones |
| `crc32c` | `CRC_32_ISCSI` if both ends are inverted |
| `crc64_be`, `crc64_nvme` | `CRC_64_ECMA_182` if it starts with 0, and `CRC_64_NVME` |
| `crc4` | Not in the catalog. Its generator is x<sup>4</sup> + x<sup>2</sup> + x + 1, and it counts single bits, not bytes |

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
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/crc-rattle.git
cd crc-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/crc.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/crc.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs and those of its tests take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "crc_rattle")
local_path_override(module_name = "crc_rattle", path = "../crc-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    const_eval = True,
    deps = [
        "@rattle//library/std",
        "@crc_rattle//crc",
    ],
)
```

`const_eval` lets the compiler work out constants of the type `Algorithm`, such as those of the catalog.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`crc/specs/Crc.antt`](crc/specs/Crc.antt). Bit i of a number is the coefficient of
x<sup>i</sup>, so `bit_xor` adds two polynomials and `* 2 ^ n` multiplies by x<sup>n</sup>:

```
remainder width divisor zero rest = rest                               -- long division, from the top down
remainder width divisor (suc n) rest =
    remainder width divisor n (cond (test_bit rest (width + n)) (bit_xor rest (divisor * 2 ^ n)) rest)

byte_in refin byte = cond refin (reversed 8 byte) (byte % 2 ^ 8)

message refin [] = 0                                                   -- the first byte has the highest powers
message refin (byte ∷ rest) = bit_xor (byte_in refin byte * 2 ^ (8 * length rest)) (message refin rest)

generator alg = 2 ^ alg.width + alg.poly % 2 ^ alg.width

fed alg register bytes =                                               -- the register, then the bytes, then zeros
    remainder alg.width (generator alg) (8 * length bytes)
      (bit_xor (register * 2 ^ (8 * length bytes)) (message alg.refin bytes * 2 ^ alg.width))

shown alg register = bit_xor (cond alg.refout (reversed alg.width register) register) alg.xorout

crc_from alg initial bytes = shown alg (fed alg (initial % 2 ^ alg.width) bytes)
crc alg bytes = crc_from alg alg.init bytes
```

Long division is a procedure too. So [`crc/specs/Lemmas/Quotient.antt`](crc/specs/Lemmas/Quotient.antt) proves that it
gives what a remainder has to be: the dividend is a multiple of the divisor plus this number, it has less than `width`
bits, and no other number is like that.

```mermaid
flowchart LR
    src["<b>crc/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>crc/specs</b><br/>what a CRC is"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>crc/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `Crc::new` | The `Crc` has this algorithm. It asks for a width from 1 to the number of bits of the type, and for nothing else |
| `checksum` | The result is `crc` of the bytes |
| `digest`, `digest_with_initial` | A register that has taken nothing, with the algorithm's start or yours |
| `Digest::update` | The register is `fed` these bytes too |
| `Digest::finalize` | The result is `shown` of the register |
| `clone` | The copy is equal |

The promises are the same for `NoTable`, `Table<1>` and `Table<16>`, and for each type. Nothing panics, and every call
ends. That a `Crc` holds the right tables for its algorithm is an invariant of the type, and the build refuses code that
breaks it.

[`crc/specs/Lemmas.antt`](crc/specs/Lemmas.antt) and the files beside it have laws for callers:

| Lemma | Says |
|:--|:--|
| `in_pieces` | However a message is cut, a `Digest` ends with the CRC of all of it |
| `begun-continued` | The same for two pieces |
| `codeword` | If the CRC follows the message, the register shows `residue` in the end, whatever the message was |
| `divides`, `remainder-lt`, `only_remainder` | `remainder` is the remainder, and the only one |

And [`crc/proofs/Catalog.antt`](crc/proofs/Catalog.antt) has a line for each of the 113 algorithms. The proof checker
divides, and compares the CRC of `123456789` with `check` and what `codeword` speaks of with `residue`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`crc/src/lib.rt`](crc/src/lib.rt), and the definition above.
- **The parameters of the catalog.** `check` and `residue` fit to the others, which would hardly be so by chance. But no
  proof can say that a name belongs to its parameters. The test compares them with the Rust crate.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `crc`, without the catalog | 337 | 259 | 1,907 |
| The catalog | 1,131 | | 393 |

Much of the proof is there to find one form for all algorithms. The register can lie at either end of a word, and a
width that isn't a whole word leaves a gap. The lemmas turn each of these cases into a single one, with the highest
power in the lowest bit, and prove the division only there.

## Design

**Two orders, one register.** If the bytes are read from their lowest bit on, the register lies at the low end of its
word, with its bits in reverse, and moves right. Otherwise it lies at the high end and moves left. So the next byte
always meets the end of the word, whatever the width is:

```mermaid
flowchart LR
    alg["<b>Algorithm</b><br/>width, poly, init,<br/>refin, refout, xorout"] --> start["<b>start</b><br/>init moves to the<br/>end that refin asks for"]
    start --> reg["<b>register</b><br/>in one word"]
    bytes["bytes"] --> how{"which<br/>table?"}
    how -- "NoTable" --> bit["8 steps<br/>for each byte"]
    how -- "Table&lt;1&gt;" --> one["1 look-up<br/>for each byte"]
    how -- "Table&lt;16&gt;" --> many["16 look-ups<br/>for 16 bytes"]
    bit --> reg
    one --> reg
    many --> reg
    reg --> done["<b>finalize</b><br/>turned for refout,<br/>plus xorout"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class start,reg,bit,one,many step
    class done good
```

**A table is division done before.** Entry b of lane k is what the byte b leaves if k more bytes of zeros follow it.
Division is linear, so the CRC of 16 bytes is the sum of 16 entries, one from each lane, and the register is added to
the first bytes. The proof is that sum:

```mermaid
flowchart LR
    reg["register"] --> add(("&#8853;"))
    b["16 bytes"] --> add
    add -- "byte 0" --> t15["lane 15"]
    add -- "byte 1" --> t14["lane 14"]
    add -- "..." --> dots["..."]
    add -- "byte 15" --> t0["lane 0"]
    t15 --> sum(("&#8853;"))
    t14 --> sum
    dots --> sum
    t0 --> sum
    sum --> next["next register"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class t15,t14,t0,dots step
    class next good
```

`Table<1>` takes 256 words of memory and `Table<16>` 4,096, so 1 KiB and 16 KiB for a CRC of 32 bits.

## API

| Part | Available |
|:--|:--|
| `Algorithm<W>` | `width`, `poly`, `init`, `refin`, `refout`, `xorout`, `check`, `residue`, with `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq` |
| `Crc<W, I>` | `new`, `checksum`, `digest`, `digest_with_initial`, `table`, `algorithm`, `Clone` |
| `Digest<W, I>` | `update`, `finalize`, `Clone` |
| `W` | `u8`, `u16`, `u32`, `u64`, `u128` |
| `I` | `NoTable`, `Table<1>`, `Table<16>`. The default is `Table<1>`, as in the Rust crate |
| The catalog | 113 constants, from `CRC_3_GSM` to `CRC_82_DARC` |

A `Crc` with tables can be kept in a `static` with `std::sync::LazyLock`, or made where the program starts.

### What is missing

- **`const fn`**: `new` is one only for `NoTable`. The two with tables are ordinary functions, since a `const fn` can't
  call the methods of a trait in Rattle. `checksum`, `digest`, `update` and `finalize` aren't `const` either.
- A `no_std` build, and platforms other than x86-64 Linux.
- SIMD and the processor's own CRC instructions. The Rust crate has none of these either.

### What is different

- A width of 0, or one that is larger than the type, is refused when the program is built, since `new` asks for a proof.
  With the Rust crate, a shift overflows there. That stops a constant from compiling and a debug build from running, and
  a release build computes something else.
- The code is generic over `W`. In the Rust crate, `new`, `checksum` and the others are written for each of the five
  types, so a function that is generic over the type can't call them there.
- `Implementation` has a type parameter and a method here, and proves something. So you could add one of your own.
- Nothing can put another algorithm into a `Crc` that has tables for the first one. In Rust, the field `algorithm` is
  public and can be changed.

In both, bits of `poly` and `init` above the width don't count, and bits of `xorout` above it are added as they are. The
documentation of the Rust crate says neither.

## Use it with an AI model

[`skills/crc-rattle`](skills/crc-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/crc-rattle
/plugin install crc-rattle@crc-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/crc-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read Modbus frames from a file, and prove that one with a wrong CRC is refused.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`crc/src`](crc/src) | The code, with its contracts, and the catalog |
| [`crc/specs`](crc/specs) | The definition of a CRC, and laws for callers |
| [`crc/proofs`](crc/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program makes 288,351 comparisons with what the Rust crate 3.4.0 gave. It goes through 199 algorithms: the
113 of the catalog, and 86 others with random parameters. Those have widths from 1 to 128, all four orders of input and
output, and some have bits above their width. Each takes 120 messages: all lengths up to 70, nine longer ones up to
4,096 bytes, and 40 random ones. For each message and each of `NoTable`, `Table<1>` and `Table<16>` there are four
results: the checksum, a digest in two pieces, one in three pieces with a random start, and a copy of that one, which
was made on the way. The parameters of the catalog are compared too. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-six planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- in the steps for one bit and one byte:
  - the generator is added for a 0, and not for a 1
  - in the other order, the second bit is looked at, and not the first
  - a byte is put one place too low
  - the seventh step starts from the result of the fifth
- in the tables:
  - the first table ends before entry 255
  - the first table starts at entry 1
  - an entry of the next table takes the wrong byte off
  - every table is made from the first one
  - the sixteenth table is left out
- in reading a message:
  - without a table, a byte meets the wrong byte of the register
  - with one table, it does too
  - with 16, the second byte is looked up in the wrong table
  - the last of 16 bytes meets the wrong byte of the register
  - one of 16 bytes is used twice, and another one not at all
  - the bytes after the last 16 are looked up in the second table
  - with one table, the bits are taken in the wrong order
  - with 16, they are too
- in the register:
  - the start value ignores the width
  - the result ignores it
  - the result is turned around when it shouldn't be
  - `init` is added to the result, and not `xorout`
  - a register of 8 bits is taken for a longer one, at each of two places
  - the byte of a register is read one place too high
  - a register moves on by 7 bits
- in the operations on words:
  - the lowest byte has 7 bits
  - an exclusive or is an or
  - a word is kept when it should be 0
- in `Crc` and `Digest`:
  - `checksum` starts with `xorout`
  - `digest` does too
  - `digest_with_initial` ignores its argument
  - `update` forgets what came before
  - `finalize` gives the CRC of no bytes
- in the catalog:
  - a wrong `check`
  - a wrong `residue`
  - a wrong generator

Each was refused because a contract was no longer proved, or a proof no longer fitted a value in the code. Four more
were refused too, but they aren't counted: some proofs name the steps of the code, and those may have failed only
because a step had another name. The sources without the bugs build again.

The build accepts an entry of the catalog that has the parameters, the `check` and the `residue` of another one. This was
tried with `CRC_16_KERMIT` and `CRC_16_XMODEM`, and the comparison with the Rust crate found it, with 1,437 failures.

</details>

## Benchmarks

One call, and the lower the better. A message has 16 KiB if nothing else is said. `Rust` is `crc` 3.4.0, compiled by
rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too.

| Algorithm | Way | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| CRC-8/SMBUS | `NoTable` | 157 µs | **122 µs** | 136 µs |
| | `Table<1>` | **35.4 µs** | 39.4 µs | 41.1 µs |
| | `Table<16>` | **5.75 µs** | 6.09 µs | 6.17 µs |
| CRC-8/BLUETOOTH | `NoTable` | **152 µs** | 603 µs | 608 µs |
| | `Table<1>` | **34.2 µs** | 40.1 µs | 40.5 µs |
| | `Table<16>` | **5.89 µs** | 6.05 µs | 6.18 µs |
| CRC-16/XMODEM | `NoTable` | 174 µs | **158 µs** | 160 µs |
| | `Table<1>` | **47.8 µs** | 54.7 µs | 51.8 µs |
| | `Table<16>` | **5.99 µs** | 6.56 µs | 6.96 µs |
| CRC-16/IBM-SDLC | `NoTable` | 196 µs | **123 µs** | 126 µs |
| | `Table<1>` | **40.5 µs** | 50.5 µs | 50.2 µs |
| | `Table<16>` | **6.02 µs** | 6.58 µs | 6.99 µs |
| CRC-32/BZIP2 | `NoTable` | 172 µs | **139 µs** | 143 µs |
| | `Table<1>` | 48.9 µs | 48.2 µs | **48.2 µs** |
| | `Table<16>` | **6.45 µs** | 7.94 µs | 7.83 µs |
| CRC-32/ISCSI | `NoTable` | 199 µs | **116 µs** | 121 µs |
| | `Table<1>` | **40.5 µs** | 46.3 µs | 48.2 µs |
| | `Table<16>` | **6.24 µs** | 7.98 µs | 7.83 µs |
| CRC-64/ECMA-182 | `NoTable` | 207 µs | 142 µs | **141 µs** |
| | `Table<1>` | **47.8 µs** | 48.7 µs | 48.3 µs |
| | `Table<16>` | **10.3 µs** | 10.7 µs | 10.6 µs |
| CRC-64/XZ | `NoTable` | 191 µs | **123 µs** | 124 µs |
| | `Table<1>` | **41.9 µs** | 48.2 µs | 47.0 µs |
| | `Table<16>` | **10.3 µs** | 10.5 µs | 10.4 µs |
| CRC-82/DARC | `NoTable` | 235 µs | 204 µs | **195 µs** |
| | `Table<1>` | **48.3 µs** | 55.0 µs | 55.2 µs |
| | `Table<16>` | **18.0 µs** | 18.1 µs | 19.1 µs |
| CRC-32/ISCSI, short | `Table<1>`, 8 bytes | 13.5 ns | **10.3 ns** | 10.7 ns |
| | `Table<16>`, 8 bytes | **13.4 ns** | 20.7 ns | 20.9 ns |
| | `Table<1>`, 64 bytes | **135 ns** | 160 ns | 159 ns |
| | `Table<16>`, 64 bytes | **30.2 ns** | 37.8 ns | 38.4 ns |
| Making a `Crc` | `Table<1>` | 1.53 µs | 425 ns | **227 ns** |
| | `Table<16>` | 6.22 µs | 4.68 µs | **4.54 µs** |

These are the best of 42 runs on a shared cloud machine with other work on it, so small differences mean little. The
bytes are random.

- **With tables**, this crate is about as fast as the Rust crate or a little faster on long messages. The method is the
  same. For 8 bytes with one table, it is slower.
- **Without a table**, it is slower for all but one algorithm, by 10 to 72 percent. The Rust crate multiplies the
  generator by the bit that falls out, and this one picks between it and 0. For CRC-8/BLUETOOTH it is 4 times as fast.
- **Making a `Crc`** takes longer here, 4 to 7 times as long for one table. In Rust that can be done when the program is
  compiled.

`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it to protect a message against changes?

Not against changes on purpose. A CRC has no key, and anybody can work out how to change a message without changing its
CRC. Use a message authentication code for that.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `crc` there.

### Which errors does a CRC find?

That depends on the generator and the length of the message, and nothing is proved about it here. What is proved is that
the result is the right remainder.

### Why does my CRC differ from another program's?

Mostly because of the parameters. Many different algorithms are called "CRC-16" or "CCITT". Take the CRC of the text
`123456789` with the other program, and look for it among the `check` values in
[`crc/src/algorithm.rt`](crc/src/algorithm.rt).

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definition in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //crc:crc.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/crc-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

[RustSec](https://github.com/rustsec/advisory-db/tree/main/crates) had no advisory for `crc` or `crc-catalog` on 21
December 2026.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

crc-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`crc`](https://github.com/mrhooray/crc-rs), and the parameters are those of
[`crc-catalog`](https://github.com/akhilles/crc-catalog), both under the MIT or Apache-2.0 license, as you choose. That
crate takes them from Greg Cook's [Catalogue of parametrised CRC
algorithms](https://reveng.sourceforge.io/crc-catalogue/all.htm). Some lemmas come from
[crc32fast-rattle](https://github.com/jiayaoqijia/crc32fast-rattle/tree/4712b4990c027b1213c249c1908061274d2d80c1). The
authors of the crates and of the catalogue have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes
from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
