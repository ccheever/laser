# validator-derive: D1 statements for JSON stage 1

[inferred] Items 1–3 of D1 in
[LLP 0006.043 §5](../llp/0006.043-proved-bulk-derivations.rfc.md#5-experiments)
and [LLP 0006.043.000 §2](../llp/0006.043.000-derivation-program.plan.md#2-milestones):
the certificate interface of §3.3 with library lemma statements, a serial
reference for JSON tier (ii) without UTF-8, an executable model of the
64-byte block algorithm, the kernel's certificate and obligations, and the
headline. Nothing is proved here. Every lemma and obligation is a
`def … : Prop`; there is no `theorem`, `sorry`, `axiom`, `native_decide` or
`unsafe` in the project. It has no dependencies, not even `../validator`.

## Files

| File | Content |
|---|---|
| `Derive/Serial.lean` | What qualifies: `Serial` (init, step, emit, accept) and its run |
| `Derive/Bulk.lean` | Generic 64-wide bulk forms: `pack`, `validMask`, `extract` (reverse/CLZ compaction), `block`, the block driver `run` |
| `Derive/Cert.lean` | `MonoidCert` and its `Obligations`, `Grouping`, `Stage`/`compose`, `WindowCert`; statements (a)–(j) |
| `Derive/Json/Reference.lean` | The serial reference: five Bools, one byte at a time |
| `Derive/Json/Block.lean` | The block model: escape trick, prefix XOR, carries, padding, valid mask; and a fast-path variant |
| `Derive/Json/Cert.lean` | Stages A–D, certificates `certA`–`certD` (data), obligations O1–O10, executable checks |
| `Derive/Json/Statement.lean` | `headline`, `headlineFast`, and the proof route as `derivation`, `blockDerivation` |
| `Diff.lean`, `diff.sh`, `words/words_index.c` | The differential and the comparison with the stage-1 words |

## The reference

[inferred] `Reference.lean` transcribes the CONTRACT.md paragraph clause by
clause. `escaped` is the parity of the backslash run before the next byte
(`escaped' = b = '\' ∧ ¬escaped`), so a quote is escaped exactly after an odd
run, in or out of strings. Unescaped quotes toggle `inside`. A byte is emitted
when it is outside a string (so not an interior byte or a closing quote) and
is an operator, or is not whitespace and its predecessor is a `boundary`
(whitespace, operator, unescaped quote, or start of input). Tier (ii)'s
refusals are a raw control byte inside a string (`failed`), an unterminated
string, and an empty index. The last needs a fifth bit, `any`, because §3.3
lets the end-of-input rule read only the last state.

## Interface: where it differs from §3.3, and why

1. [inferred] **Emission is a position; finish is accept or refuse.** `emit`
   is `σ → α → Bool` and the output is the ordered emitted positions; the
   end-of-input rule is `accept : σ → Bool`. §3.3 allows a bounded emission
   and a finishing value. JSON and UTF-8 need only this; a kernel that emits
   payloads would need `Option ω`.
2. [inferred] **`emit` and `finish` are not certificate fields.** §3.3's
   certificate carries them, with the obligation that they agree with the
   reference. Here the reference *is* a `Serial` (`reference := serial.run`),
   so that obligation is definitional and `act` acts on the reference's own
   state. If a reference is written as an arbitrary loop, that agreement
   becomes one per-kernel induction; writing references in `Serial` form
   avoids it.
3. [inferred] **`valid` is `Bool`-valued and `N` is a certificate field.**
   For JSON, every summary is Boolean, `valid` is constant, and `N` = 64 MiB
   matters only for 32-bit positions in compaction, not for any summary. So
   D1 does not exercise the length-indexed part of the interface at all
   (§3.4's `bic_combine` is the case that would).
4. [inferred] **The certificate is per stage, not one monoid.** The
   reference's step factors into four stages (escape → string parity →
   predecessor window → sticky ORs), stated as `Stage.compose`. Each stage has
   a small certificate: A is the four maps `Bool → Bool` (transition
   composition of one bit, so rung 4 on a 1-bit state), B is XOR, C is a
   window of one (rung 2), D is OR. This needs the staged composition lemma
   (c) and a simulation lemma (i) that §3.3 does not list. One monolithic
   rung-3 summary also exists: for each entering escape bit, the escape map,
   quote parity and last-byte class, plus failure and emission tables indexed
   by entering state, about 19 bits. It was not written; it matches no
   schedule the code uses.
5. [inferred] **The CPU block schedule does not use the monoid
   certificates.** This is the main finding. The block algorithm is serial
   across blocks and word-parallel within one: the escape state of 64 lanes
   comes from one 64-bit subtraction, and string parity from a six-shift XOR
   network. Neither is a reduction of the certificate's summaries, so lemmas
   (a) and (b) do not apply to them. What the proof needs instead is:
   (e) a **packed scan** rung (one-bit state for `W` lanes, checked locally
   between adjacent lanes, with the induction over lanes in the library),
   (f) lane packing, (g) compaction, (j) the valid-lane mask, and
   (h) **blocked refinement**: the induction over blocks, with a padded last
   block, early refusal, and the finish rule. O2 and O3 (the certificates'
   laws) and lemmas (a), (b), (d) are what a *block-parallel* schedule needs,
   where block-entry carries come from a scan over block summaries
   (§3.6's second schedule, D4's Metal lowering). So the §3.3 interface is
   necessary for that schedule and not sufficient for the measured one.
6. [inferred] **`PackedScan` is restricted to one-bit state.** All JSON
   stages are one bit. UTF-8's lookup is a window stage and would use (d),
   not (e); a multi-bit packed scan was not needed and was not stated.
7. [inferred] **Width is fixed at 64** in `Bulk` and (f), (g), (h), (j).
   Windows are `List` with length premises rather than `Vector`.
8. [inferred] **"Any order-preserving grouping"** is any `Grouping` tree
   whose in-order leaves are the segment, with `empty` nodes allowed
   anywhere (so the identity laws are needed). Lemma (b) quantifies over any
   family `p` where `p i` groups the first `i` elements, which covers every
   scan schedule that computes each prefix as some bracketing.
9. [inferred] **The block relation is partial.** `rel` constrains the
   scalar-predecessor carry only outside a string. The words' inside-only
   fast path leaves that carry stale, so the block carry is not a function
   of the reference state. [observed] With the strict relation, O9's
   executable check fails for the fast step (sed mutation of `relB`, then
   `lake exe derive-diff`); with the guard it passes for both steps.

## UTF-8 on paper

[inferred] `validator/Validator/Utf8/Automaton.lean` fits as follows. The
reference is a `Serial` over byte classes: state `Phase`, step
`transition`, no emission, `accept q := q == 0`. The fast form is two stages:
a window of three classes (rung 2, `WindowCert` with `k = 3`, padding the
ASCII class) whose output is `errorClass p3 p2 p1 b != 0`, then an OR
reduction (rung 3), with `clean p3 p2 p1` as the end-of-input rule.
`local_step` and `local_eof` are per-kernel obligations of exactly the
loop-free kind O1–O8 are. One gap: `scan_run` relates the two forms by
a *relation* with an existential witness (`∃ q`, the phase is
`feed q [p3, p2, p1]` and is not rejecting), not by a function of states,
and only until rejection. Lemma (i) as stated is functional, so it does not
cover UTF-8. A relational simulation "until the sticky flag is set" would
cover both, and (h) already has that shape for blocks. I did not state it;
it is question 7 below.

## Obligations

[inferred] Domain, whether it is loop-free, and the closer I expect. The
rules exclude `bv_decide` (a native axiom), so "BV" means a bit-vector goal
that `bv_decide` would close but that needs a kernel-checked proof here.

| Obligation | Domain | Loop-free | Expected closer |
|---|---|---|---|
| O1 staging, O1' emission | 5 Bools × byte (8,192) | yes | `decide` |
| O2 monoid laws A, B, D | ≤ 4-element summaries; lengths drop out (`valid` constant) | yes | `simp` then `decide` |
| O3 window C | byte × 2 Bools, windows of length 1 | yes | case split on the list, `decide` |
| O4 escape trick as packed scan | `BitVec 64` × Bool | yes | BV; kernel proof needs borrow-chain reasoning about `-` (`BitVec.getLsbD_sub`/carry lemmas). The hardest one |
| O5 prefix XOR as packed scan | `BitVec 64` × Bool | yes | BV; kernel proof by `getLsbD_xor`/`getLsbD_shiftLeft` and XOR normalization, per lane |
| O6 predecessor shift | `BitVec 64` × Bool | yes | `simp` |
| O7 lane algebra | byte × 4 Bools (4,096) | yes | `decide` |
| O8 padding neutral | 5 Bools | yes | `decide` |
| O9 per-block refinement, general and fast | carry × state × 64 bytes × `r` | **no**: a 64-step fold | Derived from O1, O4–O7 by (c), (e), (f), (i), (j) (`blockDerivation`) |
| O10 finish and stickiness | 3 + 5 Bools | yes | `decide` |

[inferred] **O9 is the one per-kernel obligation that is not loop-free.** It
needs no induction over input histories: it is a 64-lane argument from
library lemmas, and the induction over blocks is in (h). But it is
per-kernel glue, written by hand around this kernel's mask formulas. It
could move into the library if the block step were assembled from a generic
"staged packed block" combinator, with the per-stage packed obligations and
lane algebra as its only premises. I did not build that combinator. Whether
D1's stop rule ("bespoke induction over input histories") is met therefore
rests on O9: I expect it to be finite glue rather than induction, but its
cost is the open number.

## Differential

[observed] `./diff.sh` (from `validator-derive/`) builds, lists tracked
`*.json`/`*.jsonl` files of at most 256 KiB, assembles the words, dumps every
case, runs the words on them, and runs `derive-diff --words` (3 min 5 s on
Studio A; log in `.lake/diff-full.log`, not tracked). `lake exe derive-diff`
alone runs the generated families and obligation checks in 6 s.

| Family | Cases |
|---|---:|
| Tracked JSON files ≤ 256 KiB (3,407), each unchanged, 4 truncations, 3 byte flips (the harness's scheme) | 27,256 |
| Harness directed, depth to 2048, long exponent, invalid UTF-8 in strings | 94 |
| Harness truncations of both small fixtures | 54 |
| Harness exhaustive byte substitutions of both fixtures | 13,824 |
| Harness random bytes / numbers / structured (same LCG and seed) | 3,000 / 3,000 / 1,000 |
| Offsets 0–130 × 7 shapes | 917 |
| Backslash runs 1–9 ending at 50–140, in and out of strings | 2,457 |
| Quotes at 62–64 and 127 | 11 |
| Exact multiples of 64 | 28 |
| Unterminated strings | 13 |
| Bytes 0x00–0x20 in and out of strings at 60–66 | 924 |
| Random lexical streams, lengths 0–299 | 20,000 |
| **Total** | **72,578**: 42,828 accepted, 29,750 refused, **0 disagreements** |

[observed] Reference, block model and fast-path block model agree on all
72,578 (45,322 of them generated). Four mutations of the block model (no inside carry, no escape carry,
no scalar carry in, scalar carry out forced false) each produce 172–2,472
disagreements.

[observed] Obligation checks in the same run: O1, O1', O2, O3, O7, O8, O10
exhaustively; O4–O6 on 100,009 words × both carries; O9 on 20,000 random
blocks with random valid counts, for both block steps. All pass.

[observed] **The stage-1 words.** `words/words_index.c` calls
`json_stage1_index` assembled from `showcase/json/proto/stage1.s`, with 64
bytes of 0xFF padding, and checks the sentinel. Reference against the words
on all 72,578 cases: valid UTF-8, 36,557 cases, **0 disagreements**; other
inputs, 36,021 cases, 1,189 disagreements, **every one containing 0xFF**.

[observed] **Finding: the words treat 0xFF as whitespace.** `Lwhitespace`
in `stage1.s` ends in 255 at nibble 15, and the classifier tests
`table[b & 15] == b`, so 0xFF matches. The words then emit the byte after a
0xFF as a scalar start. This is harmless in both arms: the folded arm
rejects 0xFF as UTF-8, and `d-separate` calls `json_stage1_index` only after
UTF-8 validation. [inferred] It means D3's refinement of the words to this
model needs a UTF-8 premise (or at least "no 0xFF"), and that the block model
here uses the reference's byte classes rather than the tables. I worked out
by hand that the operator table matches exactly `[]{}:,` once controls are
masked; the 0xFF finding is from the observed run above.

[observed] **The harness corpus is not here.** The existing differential
reads files generated from `simdjson-data-4197c425.tgz` under the untracked
`showcase/json/bench/raw/supplied/`, absent from this worktree; the lane may
not read outside it. In its place: every generated family of
`harness/src/differential.rs` that needs no archive (same seed and LCG), and
tracked JSON files. Building the harness itself needs the simdjson tarball
too, so the "compare against one existing arm" step uses the words directly
instead, which took about ten minutes.

## Open questions for reviewers

1. Is the reference right that an escaped quote outside a string is an
   ordinary scalar byte (so the byte after it is not a scalar start)? It
   agrees with the words on every valid-UTF-8 case.
2. Should the packed scan (e) become a rung of §3.3, or should the prefix
   XOR be routed through lemma (b) with a Kogge–Stone grouping and the
   subtraction through a library lemma that `BitVec` subtraction computes a
   carry scan? The first is simpler; the second keeps one interface.
3. Should O9 be replaced by a generic staged packed block combinator in the
   library, leaving only loop-free per-kernel obligations?
4. O4 and O5 are natural `bv_decide` goals but the gate excludes its native
   axiom. What budget should a kernel-checked proof of the subtract trick
   get?
5. Should D1 also state a block-parallel headline (block summaries, a scan
   across blocks, then each block from its entry state), so that O2, O3 and
   lemmas (a), (b), (d) are exercised by a real schedule?
6. `valid` is trivial for this kernel. Does D1 still count as a test of the
   interface's length bounds, or does that need a second kernel?
7. Should (i) be replaced by a relational simulation that holds until a
   sticky failure flag is set, so that UTF-8's `scan_run` is an instance?

## Contradictions between the brief and the repository

- [observed] The brief asks for the corpus the harness uses. That corpus is
  untracked and absent (above); the repository wins.
- [observed] The brief's library lemmas (a)–(d) are not enough for the block
  algorithm the repository contains; (e)–(j) were added and are listed as
  deviations (5–7 above).

## Time

[observed] 21:30 to 22:10 PST on 2026-11-09 by `date`, about 40 minutes,
of which the corpus run was 3 and an abandoned first corpus run (all cases
held in memory, 12 GB resident) about 4.
