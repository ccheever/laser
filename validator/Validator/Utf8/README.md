# UTF-8 lookup4 algorithm proof

[observed] `Lookup.correct` proves, for every finite byte list `bs`,
`Lookup.valid bs = Spec.valid bs`. `Lookup.correct_with_padding` proves
`Lookup.validate bs padding = Spec.valid bs` for arbitrary padding, including
any 64 bytes supplied by the benchmark contract. [inferred] That theorem holds
because the model never reads the padding; it says nothing about code that
loads padding bytes into its lanes. Words that do (the frozen `arm-d` image
masks its 64-byte tail) must prove the masking separately (three blind
reviews, 2026-10-24: Fable, Grok, Sol). Empty inputs, every length,
all byte values, invalid encodings, and truncation are included. The root
`Validator` module imports the theorem. Source: `LookupProof.lean`.

[observed] The trusted `Spec.lean` imports only `Validator.Core`. Its nine
row alternatives are Unicode 17.0 [Table 3-7](https://www.unicode.org/versions/Unicode17.0.0/core-spec/chapter-3/#G27506),
consuming a complete one-, two-, three-, or four-byte scalar encoding and
repeating. It does not import the lookup model, parser automaton, or proof.

[observed] `Lookup.lean` uses the existing `BitVec 128` fragment operations.
Its three literal tables, EXT distances 1/2/3, comparisons, XOR, and EOF
thresholds transcribe the vendored simdutf 9.3.2 Arm64 implementation:
`showcase/utf8/vendor/simdutf/simdutf.cpp:15694–15700,19838–20073`.
In particular, `must_be_2_3_continuation` uses XOR of prev2 >= E0 and
prev3 >= F0; replacing it with OR changes the error bits.

[inferred] Model choices beyond the brief, from this lane rather than a
statement by ccheever:

- Use lists of `BitVec 8` bytes, pin the reviewed Unicode table to version
  17.0, and add the opt-in `utf8-check` corpus executable.
- Process every 16-byte lane through `check_utf8_bytes`, omitting simdutf's
  outer 64-byte ASCII shortcut and its stale-previous-block optimization.
  The three tables and byte error formula are literal. This theorem does
  not establish an implementation of that optional shortcut.
- Use zero-filled scratch for the last partial lane (simdutf fills scratch
  with ASCII spaces). Only copied input bytes are read; caller padding is
  unread. `Layer.flatten_eq` and `spec_append_zeros` prove the fill harmless.
- Combine per-block zero-error tests with Boolean AND instead of retaining
  an OR accumulator vector. This preserves acceptance; no intermediate
  error-vector or particular early-exit schedule is claimed.
- Use fourteen byte interval classes and a ten-phase proof-only parser,
  including a phase for an invalid lead whose error is detected on the
  following byte or at EOF. Neither is in the trusted spec or the program.
- Retain a small Rust corpus generator as `Generate.rs`, copy/compile/run
  it under `raw/utf8/`, and keep bulk corpus/log output there. Add `/raw/`
  to the root `.gitignore`: this worktree did not actually ignore it.
- Strengthen four-byte coverage to every F0–F4 lead with every possible
  three-byte suffix, as well as the requested random/mixed cases.

[observed] The proof has three links:

1. `lane_errors` and `block_scan` expose the literal vector byte windows;
   `blocks_scalar` composes them over arbitrary input length.
2. `local_step` and `local_eof` prove the lookup masks' relation to the
   Table 3-7 parser on every relevant three-byte history. The history's
   witness is the parser state before its three bytes; the next witness
   is its first transition. This avoids assuming that arbitrary four-byte
   windows are valid or treating XOR as OR.
3. `grammar_spec`, `run_grammar`, and `valid_classify` connect the parser
   to the independent spec; `spec_append_zeros` removes scratch fill.

[observed] Finite identities use ordinary kernel `decide`. The first complete
Automaton build took 20.39 s; the four-class grammar tag build took about
24 s. No `decide` obligation required a different evaluator. During development,
expanding all nested parser conditionals through the generic `apply_ite`
simp rule hit recursion limits; a finite `four_tags` identity and a specialized
`run_if` lemma replaced that simplification. Other failed development builds
involved List API names, numeral normalization, Bool-AND/equality precedence,
and simplifier transparency for dependent `if` instances. No obligation remains
failed. There are no proof holes, added axioms, or native-evaluator proofs.

[observed] A root-module Lean audit checks the two theorem types explicitly.
`#print axioms` for `Lookup.correct`, `correct_with_padding`, `scalar_correct`,
and `blocks_scalar` lists only `propext`, `Classical.choice`, `Quot.sound`;
`local_step`, `block_scan`, `Layer.lane_previous`, and `Layer.flatten_eq`
need only `propext` and `Quot.sound`. Source: `raw/utf8/axioms.log` and the
retained print commands in `LookupProof.lean`.

[observed] Physical Lean lines (`wc -l`, including comments and blank lines):

| Category | Files | Lines |
|---|---|---:|
| New generic layer | Layer (39), LayerChunks (67) | 106 |
| UTF-8 obligations and proof-only definitions | Classes (113), Automaton (84), Grammar (168), ByteProof (137), LookupProof (68) | 570 |
| Trusted spec / functional program | Spec (40), Lookup (56) | 96 |
| Executable evidence | Check | 32 |
| Import wrapper | Validator/Utf8.lean | 3 |
| Total under Utf8 plus its wrapper | | 807 |

[observed] An additional one-line root import, four lakefile lines, and the
79-line standalone Rust generator are outside that Lean total. Reused layer
sources are unchanged: Showcase/Fragment (176), LaneLemmas (150), and
Variant/LayerOps (54), 380 physical lines. New source files are all below
1,500 lines. No dependency, blocking check, LLP status change, or machine-word
semantics change was added.

[observed] Verification commands (from the repository root unless stated):

- `rustc -O raw/utf8/generate.rs -o raw/utf8/generate`: pass; zero external crates.
- `raw/utf8/generate short raw/utf8/short.bin`: 16,843,009 cases, exhaustive
  lengths 0–3; 2,668,545 valid / 14,174,464 invalid according to Rust.
- `raw/utf8/generate four raw/utf8/four.bin`: 2,310,720 cases, comprising all
  1,310,720 F0–F4/continuation triples plus 1,000,000 unrestricted random
  triples; 1,060,881 valid / 1,249,839 invalid.
- `raw/utf8/generate random raw/utf8/random.bin`: 1,000,000 mixed strings;
  406,910 valid / 593,090 invalid. Seed `0x51cafe123456789`.
- `raw/utf8/generate four-all raw/utf8/all-<hex>.bin <decimal-lead>` for
  decimal leads 240–244, followed by the checker on each file: all pass.
  Each file contains 16,777,216 cases, exhausting all three unrestricted
  trailing bytes. Five independent processes ran concurrently (one per
  lead, no subagents). Per-lead evidence:

  | Lead | Cases | Valid | Invalid | Check real seconds |
  |---|---:|---:|---:|---:|
  | F0 | 16,777,216 | 196,608 | 16,580,608 | 438.30 |
  | F1 | 16,777,216 | 262,144 | 16,515,072 | 439.07 |
  | F2 | 16,777,216 | 262,144 | 16,515,072 | 434.78 |
  | F3 | 16,777,216 | 262,144 | 16,515,072 | 433.58 |
  | F4 | 16,777,216 | 65,536 | 16,711,680 | 432.39 |

  The requested core corpus (lengths 0–3, these 83,886,080 four-byte cases,
  and 1,000,000 mixed random strings) totals **101,729,089 cases**:
  **4,124,031 valid / 97,605,058 invalid**. Every case passed Rust = Spec =
  Lookup. The earlier `four` corpus and smoke runs are additional evidence,
  excluded from this total. A Python aggregation of the seven logs asserts
  all three totals, the count identities, and the three-way agreement marker.
- `raw/utf8/generate smoke raw/utf8/smoke.bin`: 16,640 cases; every byte
  appended after ASCII prefixes of lengths 0–64; 8,320 valid / 8,320 invalid.
- `validator/.lake/build/bin/utf8-check raw/utf8/{short,four,random,smoke}.bin`
  (one invocation per corpus, each under `/usr/bin/time -p`): all pass,
  comparing Rust, Spec, and the literal vector model on each case. Times:
  406.39 s short, 58.42 s four, 67.17 s random, 1.73 s initial smoke;
  rebuilt final executable smoke: 1.62 s. These are asynchronous evidence.
- Individual `lake build Validator.Utf8.<module>` invocations from `validator/`
  for Spec, Lookup, Classes, Automaton, Grammar, Layer, LayerChunks, ByteProof,
  LookupProof: final runs all pass. An initial `lake build` from the repo root
  failed because the lakefile lives in `validator/`; subsequent commands use it.
- `/usr/bin/time -p lake build Validator.Utf8.LookupProof`: rebuild of all
  seven new proof/layer modules, with Spec and Lookup cached, pass in 52.74 s
  real / 77.08 s user / 10.85 s sys. Modules reported Layer 285 ms,
  LayerChunks 292 ms, Classes 2.8 s, ByteProof 319 ms, Automaton 21 s,
  Grammar 27 s, LookupProof 238 ms. Studio B was shared, including the
  five exhaustive four-byte differential processes; no official timing claim.
- `/usr/bin/time -p lake build` from `validator/`: pass, 295 jobs, 4.57 s
  with warmed pre-existing modules.
- `lake build utf8-check` from `validator/`: pass.
- `lake env lean -DwarningAsError=true /private/tmp/utf8-audit.lean` from
  `validator/`: pass; root import, both theorem types, eight axiom checks.
- `npm run check`: pass, 4.33 s; 22/22 caps tests, issues pass, 127 LLP docs /
  629 refs, zero errors. The caps gate uses tracked source files; no files
  were staged, so the orchestrator must rerun after adding these artifacts.
- `git diff --check`: pass. A direct Python line-count assertion checks every
  newly untracked Lean source against the 1,500-line cap.

[observed] To reproduce the generator, first run:

```sh
mkdir -p raw/utf8
cp validator/Validator/Utf8/Generate.rs raw/utf8/generate.rs
rustc -O raw/utf8/generate.rs -o raw/utf8/generate
```

[observed] Orientation: foundation is empty; LLP 0000 and LLP 0002.003 are
Draft/current. This implements the assigned UTF-8 algorithm proof, following
§3.1's trusted-boundary distinction and §11.3's layer/program cost split.
The lane read the local `llp-orient` and `style` skills. No skill hand-off is
needed. No files were staged or committed.

[inferred] Open follow-on: refine the parallel lane's actual fragment/Arm64
words to this functional model, prove any extra ASCII shortcut it chooses,
and record hardware conformance and official performance separately. This
artifact proves neither instruction words nor a native speed claim.


[observed] UTC milestones on 2026-10-24, recorded using `date -u` after
completion (the large differential runs and proof work overlapped):

| Milestone | UTC |
|---|---|
| Start | 22:24:14 |
| Local class/step and EOF lemmas checked | 22:31:40 |
| Spec plus initial full differential corpus | 22:38:09 |
| Functional vector model agrees on that same corpus | 22:38:09 |
| `Lookup.correct` and padding theorem, allowed axioms only | 22:41:02 |
| All seven final layer/proof modules rebuilt | 22:43:29 |
| Root import, full build, and independent axiom audit | 22:43:55 |
| Strengthened exhaustive four-byte corpus and total audit | 22:49:02 |
| End | 22:50:14 |

[observed] Final repository gate: `npm run check` passed in 3.36 s,
22/22 caps regressions, issue formatting passed, 127 LLP docs / 630 refs,
zero errors. `python3 ref-check` independently passed with the same counts;
`git diff --check` passed. A direct Python check verified line caps and
trailing whitespace for all twelve new Lean/Rust source files. The seven
core-corpus logs were parsed and their 101,729,089 / 4,124,031 / 97,605,058
case/valid/invalid totals asserted. End timestamp: 2026-10-24T22:50:14Z (`date -u`);
wall clock from start: 26 minutes. No files staged or committed.
