# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`checksum` gives exactly the CRC of the message.** That holds for messages of every length, and for every algorithm
whose width is from 1 to the number of bits of its type. The contracts are in [`crc/src/lib.rt`](crc/src/lib.rt), and
the CRC is defined in [`crc/specs/Crc.antt`](crc/specs/Crc.antt) as the remainder of a division of polynomials.

**A `Digest` gives the same**, from the algorithm's start value or another one, and however the message is cut. The
contracts say what each call does, and [`crc/specs/Lemmas.antt`](crc/specs/Lemmas.antt) has the law for all of them
together.

**The remainder of the definition is the remainder.** [`crc/specs/Lemmas/Quotient.antt`](crc/specs/Lemmas/Quotient.antt)
proves the theorem of division for it: what is divided is a multiple of the generator plus this number, the number has
less than `width` bits, and it is the only one.

**`NoTable`, `Table<1>` and `Table<16>` agree**, since the contract is the same. The tables are made when the program
runs, and it is proved that each entry is right.

**The `check` and `residue` of each algorithm in the catalog are right.**
[`crc/proofs/Catalog.antt`](crc/proofs/Catalog.antt) has a line for each of the 113, and the proof checker works them
out from the definition. The residue is what the register shows after any message and its own CRC, by the lemma
`codeword`. 
**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 288,351 comparisons give the same results. The contracts say nothing of the crate |
| Does a name in the catalog belong to its parameters? | The test compares each with the Rust crate. A proof can only say that `check` and `residue` fit to the others |
| Which errors does a CRC find? | Nothing |
| What does `table` give? | The tables that are used, which are proved right. But the contract of `table` doesn't say so |
| Does `{:?}` of an `Algorithm` give the right text? | Nothing, and no test looks at it |
| What if `xorout` has bits above the width? | They are in the result, as in the Rust crate, and the definition says so |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of a CRC**, about 70 lines. The catalog is a good check on it: 113 published values come out right.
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
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
