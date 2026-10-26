# A verified native lexer: result

<!-- @ref LLP 0002.003#4-sequence-gates-and-cost — S5, the result: the statement, audit, held-out tables, ELF port and a write-up an outside reader can check -->

[observed] This page reports one result and how to check it. Coding agents
produced Arm64 machine code for a product lexer. A Lean 4 theorem, checked
by Lean's kernel, says the machine code refines the lexer's specification on
every valid input. No C compiler, LLVM, rustc, assembler or linker is
trusted for that claim.

On 1.45 MB of real source text, the fastest proved image runs in 7.6 ms.
That is 2.8× slower than the same lexer compiled through C with `clang -O3`,
and 5.2× slower than a hand-tuned Rust lexer that uses NEON. The plan, the
decisions and the full records are in
[LLP 0002.003](../../llp/0002.003-validated-native-backend.rfc.md) §11 and
[LLP 0002.003.001](../../llp/0002.003.001-s4-search-record.research.md).

## 1. What is proved

[observed] **The program.** It is the lexer of Laser's own toolchain
(`ladder/02-lexer`). Its specification is its intermediate representation
(IR) in a small systems fragment, frozen as Lean definitions in
[`fragment/ir/`](fragment/ir/). The fragment's syntax tracks the Laser
source ([`fragment/`](fragment/)) nearly one-to-one, so the two can be
compared by eye. The interface is fixed by [CONTRACT.md](CONTRACT.md):

- UTF-8 source with 64 bytes of LF padding;
- caller-supplied token, refusal and scratch buffers;
- a private frame region;
- at most 20 refusals.

[observed] **The headline theorem.** For the fastest image, in
[`validator-s4v2r/S4V2R/V2/Headline.lean`](../../validator-s4v2r/S4V2R/V2/Headline.lean):

```lean
theorem lexer_shape_recipe_refines : Refines lexerS3 shapeRecipeImage.toArtifact
```

`#print axioms` reports only `propext`, `Classical.choice` and `Quot.sound`.
The package's admission audit finds no `sorry`, no added axiom and no
implementation override in 43,544 reachable declarations.

[observed] **What `Refines` says.**
[`Refines`](../../validator/Validator/Showcase/FragmentV1Machine.lean) and
[`RefinesAt`](../../validator/Validator/Showcase/FragmentV1Relation.lean)
say the following. The image's words are fixed by a literal theorem, and the
image is placed and entered as the contract says
(`MachineEntry`, `ArtifactEntryFor`). Then, for every input that satisfies
the contract, the specification and the machine code both run to completion.
The machine runs under the Lean Arm64 instruction semantics in
[`validator/Validator/Arm64/`](../../validator/Validator/Arm64/). The run
reaches a normal return, with the same observation as the specification: the
token buffer, the refusals in order, and the three result counts.

Along the way, the machine code:

- reads and writes only the contract's buffers and its private frame;
- leaves read-only input unchanged;
- fetches only from the image;
- keeps the stack pointer constant;
- leaves the platform register x18 and the frame pointer x29 unchanged;
- restores the callee-saved registers and the link register on return.

Total correctness on valid inputs is part of the statement. The theorem
says nothing about inputs that violate the contract.

[observed] **Other proved images.** Each has the same statement:

| Image | Theorem | Words |
|---|---|---:|
| S3 | `Validator.S3.lexer_encoded_refines` | 17,785 |
| homes | `…FragmentV1.S4Homes.lexer_encoded_refines` | 11,542 |
| recipe | `…S4Homes.Recipe.lexer_encoded_refines` | 10,024 |
| V2-lite | `S4V2R.Lite.lexer_lite_recipe_refines` | 9,723 |
| V2 | `S4V2R.V2.lexer_shape_recipe_refines` | 8,324 |

- **S3**, the first proved image, was produced by the generic verified
  lowering.
- **homes and recipe** came from better register homes and two instruction
  recipes.
- **V2-lite and V2** come from a reshaped lexer. Its changed functions are
  separate programs proved to refine the frozen ones.

## 2. What is trusted

[observed] `laser audit <image>` prints the trusted base, resolved to file
hashes in this checkout ([AUDIT.md](AUDIT.md) has the full output for V2).
It follows LLP 0002.003 §3.1:

1. **Lean's kernel** (v4.34.1).
2. **The Arm64 instruction semantics** at a pinned revision. Its conformance
   record holds 49,152 random cases over the model's 192 instruction
   forms, all agreeing with an Apple M5 Ultra
   ([RECORD.md](../../validator/conformance/RECORD.md)). That is evidence,
   not proof, that the model matches the hardware.
3. **The fragment semantics and the theorem statement.**
4. **The frozen IR as the specification.** The Laser source and 32 goldens
   are readable companions.
5. **The entry contract:** calling convention, buffer layout and padding.
6. **The Laser front end** that produced the IR. Its source-to-IR step is
   not proved; that is stage S6.
7. **The loader that maps the image:** dyld on macOS; on Linux, the kernel's
   ELF loader and static musl startup.

[observed] **Not trusted:** the compiler that produced the words, its
register allocator and encoder, the object writers, and every C or Rust
compiler, assembler and linker.

[observed] **Deployment checks.** The binaries that were timed carry the
words in an object file. Before any timing, an extractor that shares no code
with the writer checks two things. First, the executable file's image
section equals the literal words byte for byte. Second, the memory actually
loaded at the address that will be called equals them too.

- **macOS:** [`arm-d/src/extractor.rs`](arm-d/src/extractor.rs), for Mach-O.
- **Linux:** [`arm-d/src/elf_extractor.rs`](arm-d/src/elf_extractor.rs),
  for ELF. It rejects relocations into the image and page sharing with
  writable segments.

These checks are evidence that the timed code is the proved code. They do
not prove the OS, the harness or the benchmark.

## 3. Results

[observed] **Inputs.** The corpus is the 620 `.contract` files of the exact2
repository at `82556569`. They are split by the SHA-256 of their paths into
310 development and 310 held-out files. All search and tuning used the
development files only. The held-out split was generated and opened only
after the result was fixed
([provenance](bench/recorded/2026-10-26-studio-a-heldout-s5.md)). One file
in each split is refused by the reference lexer, and the accepted
concatenations leave it out.

[observed] **Arms.**

- **(b):** a hand-written Rust lexer with NEON intrinsics and a bump arena,
  written to the same contract. This is the strong unverified bar.
- **(c):** the same Laser lexer through Laser's C emitter and `clang -O3`.
- **(d):** the proved images.

All arms produce identical spans on all 620 files and on the 32 goldens.

[observed] **Studio A** (Apple M5 Ultra, macOS, quiet). Each figure is the
median of nine interleaved round medians of 51 timed iterations:

| Arm | dev, 1,451,061 B (ms) | held-out, 1,094,188 B (ms) | held-out × (c) | held-out × (b) |
|---|---:|---:|---:|---:|
| (b) Rust + NEON | 1.456 | 1.030 | 0.53 | 1.00 |
| (c) C `-O3` | 2.727 | 1.935 | 1.00 | 1.88 |
| (d) S3 | 29.825 | 21.238 | 10.98 | 20.63 |
| (d) homes | 22.969 | 16.267 | 8.41 | 15.80 |
| (d) recipe | 18.719 | 12.883 | 6.66 | 12.51 |
| (d) V2-lite | 14.773 | 10.519 | 5.44 | 10.22 |
| (d) **V2** | **7.598** | **5.456** | **2.82** | **5.30** |

Records: [dev](bench/recorded/2026-10-26-studio-a-cat-s4.md),
[held-out](bench/recorded/2026-10-26-studio-a-heldout-s5.md).

[observed] **Linux Arm64.** The same proved words, packaged as ELF, ran in
an Ubuntu VM (Linux 7.0) on the same machine:

- all five images passed the ELF file and loaded-memory checks;
- all 32 goldens passed;
- 1,710 span comparisons against arm (b) on the dev files, and again on the
  held-out files, gave 0 failures;
- V2 took 5.464 ms on the held-out input, within 1% of macOS
  ([record](bench/recorded/2026-10-26-studio-a-linux-vm-s5.md)).

The theorem is unchanged on Linux. The image makes no system calls. A scan
of every code word ([`arm-d/scan_registers.py`](arm-d/scan_registers.py))
finds no use of x18 or x29. The proved contract already gives the AAPCS64
preservation guarantees.

## 4. How to check it

[observed] From a checkout of this repository, on an Arm64 Mac:

```sh
# The audit: trusted base, headline, axioms, admissions, image hash.
cargo run -q -p laser-cli -- audit s4v2 --human
# The same, re-running Lean's audit and a bounded kernel replay.
cargo run -q -p laser-cli -- audit s4v2 --check --human
# Full-closure kernel replay of every declaration the audit imports.
# 9,478 s and 67.2 GB peak resident on an M5 Ultra.
(cd validator-s4v2r && lake build && LEAN_NUM_THREADS=1 lake env leanchecker --fresh S4V2R.Axioms)
# Build the timed binary. The build runs the receipt and the independent
# Python literal check.
ARM_D_IMAGE=s4v2 RUSTFLAGS='-C target-cpu=native' \
  CARGO_TARGET_DIR=showcase/lexer/arm-d/target/s4v2 \
  cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml
showcase/lexer/arm-d/target/s4v2/release/arm-d --goldens ladder/02-lexer/fixtures
```

[observed] **Corpus and timing.** Regenerating the corpus needs the exact2
repository at the pinned commit: `node showcase/lexer/bench/corpus.mjs`.
After that, `showcase/lexer/bench/same-spans.mjs` checks span equality, and
`showcase/lexer/bench/run.mjs` times the arms ([bench README](bench/README.md)).
The Linux build and VM check are in the
[arm-d README](arm-d/README.md#linux-arm64).

## 5. How it was produced

[observed] **Agents.** Coding agents wrote the Lean development, the
compiler, the proofs and the benchmark arms. They worked in parallel lanes,
one model session per lane, mostly GPT-6.1 Sol at extra-high effort. An
orchestrating agent (Claude) sequenced and merged the lanes, under
ccheever's direction. Each S4 proof had three blind reviews from
different model families: Sol, Grok 4.7 and Claude Fable 5.1. The review
artifacts are in [`llp/reviews/`](../../llp/reviews/). Each proved image
passed an exact admission audit before it merged.

[observed] **Effort, in agent wall-clock time per lane:**

| Stage | Work | Effort |
|---|---|---|
| S1 | One scanning step, proved to the words | About 2 hours |
| S3 | The generic verified lowering and the first whole-lexer theorem | About 56 lane-hours over about 16 hours |
| S4 | Four faster proved images | About 68 lane-hours |

The S4 figure is an approximate sum that includes retried sessions.

[observed] **Search with re-proof.** S4 searched for faster variants and
proved each winner to the words before accepting it. The biggest gain came
from reshaping four lexer functions:

- flattening `emit`;
- making `ident_end` range-based;
- scalarizing the locals of `scan_line` and `lex_spans`.

Each reshaped function is a separate program proved to refine the frozen
one. The orchestrator also ruled that V2 changes code, not algorithm, so
arm (b) needs no port of it (LLP 0002.003.001 decision 13).

## 6. Limits

- [observed] **Speed.** The proved code is 2.8× slower than `clang -O3` on
  the same lexer, and 5.3× slower than hand-tuned NEON Rust. The plan's
  parity bar against arm (c) is not met. All five proved images are scalar:
  the register scan found no SIMD instructions in them. The fragment's
  vector operations were proved for one scanning step in S1, but they are
  not in the shipped lexer.
- [observed] **The front end is trusted** until S6. The claim starts at the
  frozen IR, not at the `.lsr` source.
- [observed] **The instruction semantics are trusted.** They are checked
  against one core by finite random testing, not derived from Arm's
  specification. Linux hardware conformance is not separately recorded,
  though it is the same hardware.
- [observed] **The audit relies on checked-in receipts** by default, and
  `--check` replays only a bounded set of modules. Full-closure replay is the
  separate, slow command above.
- [inferred] **Agent effort figures are wall-clock lane time.** They are not
  comparable to human-hours.

## 7. Prior art

[observed] This work follows a line of verified systems that prove code close
to the machine, or prove the compiler:

- [CompCert](https://xavierleroy.org/publi/compcert-CACM.pdf) (Leroy, CACM
  52(7), 2009) proves a C compiler correct in Coq. Laser instead proves each
  output, and trusts no compiler.
- [CakeML's verified backend](https://cambridge.org/core/journals/journal-of-functional-programming/article/verified-cakeml-compiler-backend/E43ED3EA740D2DF970067F4E2BB9EF7D)
  (Tan et al., JFP 29, 2019) proves a compiler down to ARMv8 and other
  machine code in HOL4.
- [Vale](https://www.usenix.org/conference/usenixsecurity17/technical-sessions/presentation/bond)
  (Bond et al., USENIX Security 2017) verifies hand-written assembly.
- [EverCrypt](https://eprint.iacr.org/2019/757) (Protzenko et al., IEEE S&P
  2020) combines verified C and Vale assembly in a cryptographic provider that
  matches unverified speed.
- [Jasmin](https://www.dcc.fc.up.pt/~hpacheco/publications/ccs17.pdf)
  (Almeida et al., CCS 2017) pairs a low-level language with a verified,
  predictable compiler.
- [Fiat Cryptography](https://adam.chlipala.net/papers/FiatCryptoSP19/)
  (Erbsen et al., IEEE S&P 2019) derives fast field arithmetic from
  high-level code with proofs.
- [s2n-bignum](https://github.com/awslabs/s2n-bignum) proves Arm64 and x86
  machine code in HOL Light against an ISA model.
- [LNSym](https://reservoir.lean-lang.org/@leanprover/lnsym) is an Armv8
  symbolic simulator in Lean, used to prove AWS-LC's SHA-2 assembly.

[inferred] **What is different here.** The verified routines above are
cryptographic and written by experts. This is a general-purpose lexer
lowered from a high-level language, and agents produced both the code and
its proofs. Further optimized variants were then found by search and
re-proved to the machine words. The cost is the speed gap above.
