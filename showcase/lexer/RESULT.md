# A verified native lexer: result

<!-- @ref LLP 0002.003#4-sequence-gates-and-cost — S6 source binding and audit integration; S5, the result: the statement, audit, held-out tables, ELF port and a write-up an outside reader can check -->

[observed] This page reports one result and how to check it. Coding agents
produced Arm64 machine code for the core of a real lexer. A Lean 4 theorem,
checked by Lean's kernel, says the checked-in Laser source completes from a
faithful initial state with the same observation as the machine code on every
input that meets its contract. S6 composes source-to-IR refinement with each
image's proved refinement of the frozen intermediate representation (IR). No front end,
backend compiler, C compiler, LLVM, rustc, assembler or linker is trusted
for the bound lexer fragment.

[observed] The core finds token spans and refusals. The run excludes file
reading, input validation, buffer setup, value conversion and JSON projection;
the theorem excludes value conversion and projection. The fastest proved image
is now **the laid-out dscan image (`layout`)**: **0.809–0.835× arm (c)**,
the same Laser lexer through C and `clang -O3`, across the development and
held-out v2 sessions in the
[2026-11-01 Studio A record](bench/recorded/2026-11-01-studio-a-layout3.md#v2-the-checker-compatible-re-plan).
That record measured `dscan-layout2` before its proof; all 5,948 linked words,
including pool and padding, now equal the proved SliceG constant and the
[tracked export](arm-d/image/layout/lexer-image.words). The
[integration notes](../../validator-layout/Layout/Dscan/Integration/NOTES.md)
give the SHA-256 chain. No new timing run is included. The earlier proved
`dscan` measured 0.986–1.001× arm (c).

<!-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — the proved measured v2 layout supersedes the unproved handoff. -->

[inferred] These sessions put the proved image about 17% ahead of arm (c)
on this workload. The recorded shared-machine measurements do not establish
confidence bounds or a result on other workloads. The plan and decisions are
in [LLP 0002.003](../../llp/0002.003-validated-native-backend.rfc.md) §11 and
[LLP 0002.003.001](../../llp/0002.003.001-s4-search-record.research.md).

## 1. What is proved

[observed] **The program.** It is an indent-aware lexer for exact2's
declarative language, written in Laser: ladder rung 2,
[`ladder/02-lexer`](../../ladder/02-lexer/). Its frozen behavior differs from
the current exact2 implementation in a few cases that CONTRACT.md documents,
including whitespace, reset keywords and escapes. Its source meaning is a
bounded surface semantics, independently bound to
the checked-in `.lsr` files by `validator-s6/check_source.py`. Its proved
intermediate program is the IR in a small systems fragment, frozen as Lean
definitions in
[`fragment/ir/`](fragment/ir/). The IR comes from the Laser source in
[`fragment/`](fragment/) through named elaborations
([FRAGMENT.md](../FRAGMENT.md) §4). The interface is fixed by
[CONTRACT.md](CONTRACT.md):

- valid UTF-8 source of at most 16,777,214 bytes, with 64 bytes of LF
  padding;
- caller-supplied token, refusal and scratch buffers;
- a private frame region;
- at most 20 refusals.

[observed] **The source headline.** For the fastest audited image, in
[`validator-s6final/S6Final/Headlines.lean`](../../validator-s6final/S6Final/Headlines.lean):

```lean
theorem layout_source_refines : S6.Root.SourceRefines Layout.Dscan.layoutImage.toArtifact
```

[observed] It applies `S6.source_refines` to this image's own theorem below. The shared
S6 receipt records exactly `propext`, `Classical.choice` and `Quot.sound` for
the generic theorem and all twelve instantiations, with zero admissions.
Its current declaration and source counts are captured in the
[S6 receipt](arm-d/image/s6/audit-receipt.json); it finds no project execution
overrides. The source inventory includes tracked and new unignored sources,
so ignored scratch drivers and caches cannot change its count.
`SourceRefines` retains the complete image entry, safety and ABI guarantees;
it adds finite source completion from the faithful source entry, equal
observation, complete shared memory/initialization equality and admitted root
trap correspondence. Its definition is in
[`S6/Root/Refinement.lean`](../../validator-s6/S6/Root/Refinement.lean).

[observed] **The image theorem.** For the same image, in
[`validator-layout/Layout/Dscan/Proved.lean`](../../validator-layout/Layout/Dscan/Proved.lean):

```lean
theorem Layout.Dscan.lexer_layout_dscan_refines :
  Refines lexerS3 (Layout.Dscan.Candidate.image
    ⟨Layout.Dscan.SliceG.words, Layout.Dscan.SliceG.map⟩).toArtifact
```

[observed] `#print axioms` reports exactly `propext`, `Classical.choice` and
`Quot.sound` for the headline; the new literal theorem uses only standard
axioms. The [layout receipt](arm-d/image/layout/audit-receipt.json) records
the literal report and the admission audit's declaration counts. It finds no
`sorry` and no added axiom, and no project declaration with an
`implemented_by` or `extern` override.

[observed] **What `Refines` says.**
[`Refines`](../../validator/Validator/Showcase/FragmentV1Machine.lean) and
[`RefinesAt`](../../validator/Validator/Showcase/FragmentV1Relation.lean)
say the following. `Refines` places and enters whatever words the image
contains (`ArtifactEntryFor`, `MachineEntry`). A separate literal theorem,
`Layout.Dscan.layoutImage_words_literal`, pins those words, and the audit checks the
image file against it.

For every input that meets `InputContract`, `MachineEntry` and
`ArtifactEntryFor`, the specification and the machine code both run to
completion, and the machine returns normally. The machine runs under the
Lean Arm64 instruction semantics in
[`validator/Validator/Arm64/`](../../validator/Validator/Arm64/). Both
return the same observation:

- the three result counts;
- the initialized token prefix of length `ntok` when there are no
  refusals, or otherwise the refusal prefix of length `nref`.

The other buffer, the unused capacity and the scratch arrays are not
compared.

Along the way, the machine code:

- writes only the token, refusal and scratch buffers and its private frame;
- reads only those regions, the source, the image and its constant pools;
- leaves every read-only region unchanged;
- fetches only from the image;
- keeps the stack pointer constant;
- leaves the platform register x18 and the frame pointer x29 unchanged;
- restores the callee-saved registers, the full v8–v15 vector registers and
  the link register on return.

Termination on valid inputs is part of the statement. The theorem says
nothing about inputs that violate the contract.

[observed] **All twelve proved images.** Each refines the same frozen `lexerS3`;
`laser audit <name>` selects its corresponding source instantiation and literal receipt:

| Image | Theorem | Words |
|---|---|---:|
| S3 (`s3`) | `Validator.S3.lexer_encoded_refines` | 17,785 |
| homes (`s4homes`) | `…FragmentV1.S4Homes.lexer_encoded_refines` | 11,542 |
| recipe (`s4recipe`) | `…S4Homes.Recipe.lexer_encoded_refines` | 10,024 |
| V2-lite (`s4lite`) | `S4V2R.Lite.lexer_lite_recipe_refines` | 9,723 |
| V2 (`s4v2`) | `S4V2R.V2.lexer_shape_recipe_refines` | 8,324 |
| inline | `SInline.lexer_inline_recipe_refines` | 9,045 |
| promote | `SPromote.lexer_promoted_refines` | 9,063 |
| clean | `SClean.lexer_clean_refines` | 6,105 |
| tune | `STune.lexer_tuned_refines` | 6,105 |
| shape | `SShape.lexer_shaped_refines` | 6,105 |
| dscan | `SDscan.Split.Bridge.lexer_dscan_refines` | 6,105 |
| **layout** | `Layout.Dscan.lexer_layout_dscan_refines` | 5,948 |

- **S3**, the first proved image, was produced by the generic verified
  lowering.
- **homes and recipe** came from better register homes and two instruction
  recipes.
- **V2-lite and V2** come from a reshaped lexer. `emit` and `ident_end`
  are replacement functions proved to refine the frozen ones. `scan_line`
  and `lex_spans` are proved by joint lockstep relations against the frozen
  functions. Each image is then one `Refines lexerS3` theorem.

[observed] Route (b) adds inlining, promotion, cleanup, instruction recipes
and shape changes in that order. Its five unconditional headlines are in
`validator-inline/`, `validator-promote/`, `validator-clean/`, `validator-tune/`
and `validator-shape/`; the proof and timing records are
[LLP 0002.003.001 §§7.7–7.12](../../llp/0002.003.001-s4-search-record.research.md#77-route-b-layer-1-proved).

[observed] Dscan follows shape with contextual NEON substitutions at both
identifier sites, quoted contents and the root newline search (133 changed
words). Its closed bridge theorem retains the same contract and observation;
[LLP 0002.003.001 §7.14](../../llp/0002.003.001-s4-search-record.research.md#714-the-direct-scan-image-proved)
records the proof. S6 and `laser audit dscan` bind it to all 6,105 words,
including the 309-byte pool and padding. The LE image SHA-256 is
`15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806`.

[observed] `layout` reorders dscan's blocks, with checked branch/ADR
relocation and unchanged pool/padding contents. `Layout.Dscan.headline`
covers every candidate accepted by the frozen checker; its closed v2
instance is the image theorem above. The integration alias `layoutImage`
is structurally pinned to that theorem's literal words/map pair. The historical
[`image/dscan-layout-unproved/`](arm-d/image/dscan-layout-unproved/README.md)
is retained as evidence; the proved export is now `image/layout/`.

## 2. What is trusted

[observed] `laser audit <image>` prints the trusted base, resolved to file
hashes in this checkout ([AUDIT.md](AUDIT.md) has the full output for V2).
It follows LLP 0002.003 §3.1 after S6's exit criterion in §4:

1. **Lean's kernel** (v4.34.1).
2. **The Arm64 instruction semantics** at a pinned revision. Its conformance
   record holds 49,152 random cases over the model's 192 instruction
   forms, all agreeing with an Apple M5 Ultra under macOS
   ([RECORD.md](../../validator/conformance/RECORD.md)). That is evidence,
   not proof, that the model matches the hardware. The model is a total
   little-endian semantics. It assumes unaligned Normal-memory data
   accesses do not fault at EL0. It omits exceptions, address translation,
   alignment faults and system registers.
3. **The fragment semantics and the theorem statements.**
4. **The frozen IR as the proved intermediate program.** The 32 goldens
   remain evidence.
5. **The entry contract:** calling convention, buffer layout and padding.
6. **The source meaning and independent source binding.** `S6.source_refines`
   and the twelve `S6Final.*_source_refines` instantiations prove source completion
   and the same observation as each image. The surface syntax, arithmetic,
   permissions, control flow, declarations, literal-kind reconstruction, joint
   boundary and root entry/observation definitions express the trusted meaning.
   Entry inputs include `Simple.tokenBuffer` and `savedBase`.
   `SourceValues.lean` and `check_source.py` bind those terms to the complete
   `.lsr` package inventory under the checker's lexical normalization. Python 3,
   its standard library, filesystem I/O and Lean export execution remain
   outside the kernel theorem. [AUDIT.md](AUDIT.md) lists their current hashes.
7. **The loader that maps the image:** dyld on macOS; on Linux, the kernel's
   ELF loader and static musl startup.

[observed] **Not trusted:** the compiler that produced the words, its
front end, register allocator and encoder, the object writers, and every C
or Rust compiler, assembler and linker. The front end still produces the
frozen IR; the source-to-image theorem has no premise about that producer.

[observed] **Deployment checks for the original S3/S4 runs.** Their timed
binaries carry the words in an object file. Before timing, an extractor that
shares no code with the writer checks two things. First, the executable file's image
section equals the literal words byte for byte. Second, the memory actually
loaded at the address that will be called equals them too.

- **macOS:** [`arm-d/src/extractor.rs`](arm-d/src/extractor.rs), for Mach-O.
- **Linux:** [`arm-d/src/elf_extractor.rs`](arm-d/src/elf_extractor.rs),
  for ELF. It rejects relocations into the image and page sharing with
  writable segments.

[observed] The [route-(b) timing records](bench/recorded/2026-10-29-studio-a-shape.md)
pin the complete image bytes and report their presence in the earlier timed
binaries. The new named route-(b) exports use the common
[arm-d adapter](arm-d/src/adapter.rs), including its file and loaded-memory
equality checks. The [2026-10-30 Linux record](bench/recorded/2026-10-30-studio-a-linux-vm-route-b.md)
runs those checks on all ten images under Linux.

These checks are evidence that the timed code is the proved code. They do
not prove the OS, the harness or the benchmark.

## 3. Results

[observed] **Fastest proved image (`layout`).** The measured v2
`dscan-layout2` executable has SHA-256
`6ec55c74d0f9c6bacefd40eb0e111a1354f8956a04053ad8fbe97190d4c62bf8`.
Its complete symbol-backed image equals the proved export: 23,792 bytes,
SHA-256 `90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b`.
The four Studio A session ratios to arm (c) are **0.809, 0.823, 0.830, 0.835**
(dev order 1, dev order 2, held-out order 1, held-out order 2). See the
[v2 record](bench/recorded/2026-11-01-studio-a-layout3.md#v2-the-checker-compatible-re-plan)
for load and method; the older tables below retain their dated measurements.

[observed] **Inputs.** The corpus is the 620 `.contract` files of the exact2
repository at `82556569`. They are split by the SHA-256 of their paths into
310 development and 310 held-out files. All search and tuning used the
development files only. S0 allowed aggregate accepted and refused counts
over the held-out files from the reference lexer. Beyond that, held-out
inputs were kept out of tuning and search. Held-out evaluation was unsealed
for S5 at 2026-10-26T20:00:05Z, after the result was fixed, when both
splits were regenerated from the pin
([provenance](bench/recorded/2026-10-26-studio-a-heldout-s5.md)). One file
in each split is refused by the reference lexer, and the accepted
concatenations leave it out.

[observed] **Arms.**

- **(b):** a hand-written Rust lexer with NEON intrinsics and a bump arena,
  written to the same contract. This is the strong unverified bar.
- **(c):** the same Laser lexer through Laser's C emitter and `clang -O3`.
- **(d):** the proved images.

[observed] The original S3/S4 arms produced identical spans on all 620 files
and the 32 goldens ([S5 record](bench/recorded/2026-10-26-studio-a-heldout-s5.md)).
The later [route-(b) records](bench/recorded/2026-10-29-studio-a-shape.md)
record their own span comparisons; the
[2026-10-30 Linux run](bench/recorded/2026-10-30-studio-a-linux-vm-route-b.md)
compares all ten images against arm (b) on all 620 files and the goldens.

[observed] **Original S3/S4 results, 2026-10-26, Studio A** (Apple M5 Ultra, macOS, quiet). Each figure is the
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

[observed] **Route (b), 2026-10-29, Studio A.** The
[layer-3 record](bench/recorded/2026-10-29-studio-a-tune.md) measures inline
at 2.48–2.56× arm (c), promotion at 2.19–2.26×, cleanup at 1.80–1.85× and
tune at 1.52–1.59× across its development and held-out sessions. The later
[shape record](bench/recorded/2026-10-29-studio-a-shape.md) measures shape
at 1.38–1.41× on development and 1.37–1.40× on held-out. These are ratios
within each recorded session; the older table above is retained as dated
evidence, with its original comparison arms.

[observed] **Shape against arm (b), 2026-10-30, Studio A** (load 3.5–3.9,
not quiet). Medians of nine interleaved round medians, forward and reversed
order ([record](bench/recorded/2026-10-30-studio-a-shape-vs-b.md)):

| Arm | dev (ms) | held-out (ms) | × (b) | × (c) |
|---|---:|---:|---:|---:|
| (b) Rust + NEON | 1.676–1.680 | 1.204–1.209 | 1.00 | 0.52–0.54 |
| (c) C `-O3` | 3.111–3.155 | 2.275–2.296 | 1.85–1.91 | 1.00 |
| (d) **shape** | **4.371–4.395** | **3.193–3.197** | **2.61–2.65** | **1.39–1.41** |
| (d) tune | 4.911–4.932 | 3.514–3.546 | 2.92–2.94 | 1.53–1.59 |

[inferred] Most of the distance to arm (b) lies between arm (c) and arm (b).
Arm (c) compiles the same frozen algorithm with an optimizing compiler and
no proof, so that part is not a cost of proving.

[observed] **Linux Arm64 (original five S3/S4 images).** The same proved words, packaged as ELF, ran in
an Ubuntu VM (Linux 7.0) on the same machine:

- all five images passed the ELF file and loaded-memory checks;
- all 32 goldens passed;
- two runs each made 1,710 span comparisons of the five images against
  arm (b), with 0 failures: 1,550 on 310 corpus files and 160 on the 32
  goldens. The first run used the dev files, the second the held-out
  files;
- V2 took 5.464 ms on the held-out input, within 1% of macOS
  ([record](bench/recorded/2026-10-26-studio-a-linux-vm-s5.md)).

[observed] **Linux Arm64 (all ten images, 2026-10-30).** The same VM ran
the five route-(b) images beside the original five
([record](bench/recorded/2026-10-30-studio-a-linux-vm-route-b.md)):

- all ten images passed the ELF file and loaded-memory checks, and the 32
  goldens;
- two runs, one on the dev files and one on the held-out files, each made
  3,420 span comparisons against arm (b), with 0 failures;
- shape took 4.323 ms on dev and 3.105 ms on held-out, 2.64× and 2.70×
  arm (b), close to the macOS ratio.

The theorem is unchanged on Linux. The image makes no system calls. A scan
of every code word ([`arm-d/scan_registers.py`](arm-d/scan_registers.py))
finds no use of x18 or x29. The theorem preserves the AAPCS64 callee-saved
registers, plus x18 and the full v8–v15 vector registers. The caller must
supply the stack pointer it wants preserved. The image is not a C function
that returns a three-word struct: its arguments are in x0–x6, and the three
counts come back in x0–x2.

## 4. How to check it

[observed] From a checkout of this repository, on an Arm64 Mac:

```sh
showcase/lexer/regenerate-route-b.sh # Route (b) input replay and original hash pins; ~20s with warm Lean dependencies (Studio B).
# The audit: trusted base, headline, axioms, admissions, image hash.
cargo run -q -p laser-cli -- audit layout --human
# The same, re-running Lean's audit and a bounded kernel replay.
cargo run -q -p laser-cli -- audit layout --check --human
# The shared S6 theorem/instantiation axiom audit, without image replay.
cargo run -q -p laser-cli -- audit s6 --check --human
# Full-closure kernel replay of V2's image theorem (S4V2R.Axioms). It does
# not import S6; a full-closure replay of S6Final.Axioms is not yet recorded.
# The replay alone, after `lake build`, took 9,478 s and 67.2 GB peak
# resident on an M5 Ultra (Studio B, tree 23a3f32b).
(cd validator-s4v2r && lake build && LEAN_NUM_THREADS=1 lake env leanchecker --fresh S4V2R.Axioms)
# Build the timed binary. The build runs the receipt and the independent
# Python literal check.
ARM_D_IMAGE=layout RUSTFLAGS='-C target-cpu=native' \
  CARGO_TARGET_DIR=showcase/lexer/arm-d/target/layout \
  cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml
showcase/lexer/arm-d/target/layout/release/arm-d --goldens ladder/02-lexer/fixtures
```

[observed] **Corpus and timing.** Regenerating the corpus needs a clone of
exact2 that contains commit `82556569`:
`node showcase/lexer/bench/corpus.mjs /path/to/exact2`.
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
| S3 | The generic verified lowering and the first whole-lexer theorem | About 56 coding-lane hours over about 16 hours |
| S4 | Four faster proved images | About 68 coding-lane hours |

The S4 figure is an approximate sum that includes retried sessions. Neither
figure includes orchestration, reviews or kernel replays.

[observed] **Search with re-proof.** S4 searched for faster variants and
proved each winner to the words before accepting it. The biggest gain came
from reshaping four lexer functions:

- flattening `emit`;
- making `ident_end` range-based;
- scalarizing the locals of `scan_line` and `lex_spans`.

`emit` and `ident_end` are replacement functions proved to refine the
frozen ones. `scan_line` and `lex_spans` are proved by joint lockstep
relations against the frozen functions. The orchestrator also ruled that V2 changes code, not algorithm, so
arm (b) needs no port of it (LLP 0002.003.001 decision 13).

## 6. Limits

- [observed] **Speed.** The laid-out image measures 0.809–0.835× arm (c) in the
  [recorded Studio A v2 sessions](bench/recorded/2026-11-01-studio-a-layout3.md#v2-the-checker-compatible-re-plan).
  The v2 run reports one-minute load 2.25–2.59. These are four session
  ratios on one machine. The image uses block layout over dscan's
  cursor-local NEON scans and shape's scalar walker. The earlier shape
  design and measurements remain evidence for the unchanged scalar work.
- [observed] **Source meaning and binding are trusted.** S6 covers the bound
  closed lexer fragment, with the same entry contract and observation as the
  image proof. It does not verify the Rust front end or arbitrary Laser
  programs. The default audit checks the S6 receipt and source hashes;
  `--check` reruns its axiom audit and the independent source self-test.
- [observed] **The instruction semantics are trusted.** They are checked
  against one core by finite random testing, not derived from Arm's
  specification. The model assumes unaligned Normal-memory accesses do not
  fault at EL0. Linux hardware conformance is not separately recorded,
  though it is the same hardware.
- [observed] **The theorem covers the span and refusal core only.** Value
  conversion (string unescaping, template delimiters, f64 values), refusal
  messages and JSON
  projection happen outside `lex`, in the unverified harness.
- [observed] **The audit relies on checked-in receipts** by default, and
  `--check` replays only a bounded set of modules. Full-closure replay is the
  separate, slow command above, for V2's image theorem; S6's full-closure
  replay is not yet recorded.
- [inferred] **Agent effort figures are wall-clock lane time.** They are not
  comparable to human-hours.

## 7. Prior art

[observed] This work follows a line of verified systems that prove code close
to the machine, or prove the compiler:

- [CompCert](https://xavierleroy.org/publi/compcert-CACM.pdf) (Leroy, CACM
  52(7), 2009) proves a C compiler correct in Coq. Here, each native image
  is instead proved against the frozen IR, without trusting the backend
  compiler, encoder, assembler or linker. S6 adds a source-to-IR proof and
  independent source-term binding, removing the front end for this fragment.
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

[inferred] **What is different here.** Several of these precedents verify
cryptographic routines; CompCert and CakeML verify compilers. In this
work, agents produced both a lexer core's machine code and its proofs. They
then searched for faster variants and re-proved each one to the machine
words. The cost is the speed gap above.
