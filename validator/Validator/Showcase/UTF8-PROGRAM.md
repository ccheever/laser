# UTF-8 fragment, phase 1

[inferred] This is the orchestrator-assigned fragment representation of the
frozen [arm-d program](../../../showcase/utf8/arm-d/validate.s), implementing
[LLP 0002.003 §3.2](../../../llp/0002.003-validated-native-backend.rfc.md#32-the-fragment-a-designed-systems-sub-dialect).
It asserts no correctness or refinement theorem. The parallel `Validator/Utf8/`
specification is not imported or changed. The fragment's input is arbitrary
memory plus `Args`; its output is the zero-extended boolean in scalar local x0.

[observed] The image audit checks the frozen source SHA-256
`9e45863d59b9b59839a3e3562618259779e042f0093d461e8dfc1147c6c11742`
and complete `__text` SHA-256
`2887d9b8f7b6d6d7c16882478fc486847fda202e7d81d58f36c2c3da76827301`
from [NOTES.md](../../../showcase/utf8/arm-d/NOTES.md).
There are 196 executable words and 48 pool words, 976 bytes total.

## Conservative extensions and layout decision

[inferred] `FragmentExt.lean` adds wrapper syntax, reusing the original
`Showcase.Instr.eval`, `State`, `Cond`, and lane helpers without modifying any
existing definition or proof. This avoids adding exhaustive cases to the old
lowering proofs. Old instructions embed through `FragmentExt.Instr.base`;
`FragmentExt.Stmt.base` embeds any entire old program by calling its original
`Showcase.exec` with identical fuel and state. The new producer rejects opaque
old programs explicitly; their existing producer remains available unchanged.
The new operations are EOR, UMAXV into a zero-extended byte lane, FMOV of the
low 32 vector bits, encodable 64-bit AND masks, scaled-offset Q loads, and
CMP/CSET with 32-bit operands. The latter three transfers avoid extra
materialization instructions in the frozen image.

[inferred] Logical immediates deliberately support the N=1 subset: a rotated
run of 1..63 ones in 64 bits, represented by `onesMinusOne` and `rotate`.
The rounded-length mask is `(57,58)`, and the remainder mask is `(5,0)`.
This is sufficient here without importing Arm64 decoding into source semantics.

[inferred] The loop is an explicit `doWhile`, protected by an ordinary entry
`ite`. Its semantics executes the body before testing the condition and consumes
one fuel unit per executed iteration. `Utf8Layout.lower` has a special case for
a body ending in `bitIf`: it emits the false arm and true arm with one bottom
CMP/B.cond latch in each. The ASCII arm gets one exit branch after its latch;
the Unicode arm falls through to the tail. The two advances remain explicit in
the source arms. This makes a later proof local: the same iteration invariant
and rank cover both post-body latch states. A general arbitrary-jump semantics
and an additional loop-header simulation are unnecessary. This is an inferred
cost judgment; phase 1 does not prove that lowering rule.

[observed] `Utf8Layout.lean` computes the full instruction list and relative
offsets from the structured program. `Utf8Encode.lean` encodes that list and
rejects unsupported forms and failed decoder round trips. The executable audit
compares every produced word with the frozen image, including its pool. The
assembly, its macro expansion, and its register assignment are unchanged.

## Entry contract

[inferred] `Utf8Program.Args` contains `src : Addr` and `n : Nat`.
`initial` puts them in scalar x0 and x1 and zeroes other source locals;
`Contract readable a` requires
`src.toNat + n + 64 ≤ 2^64` and readability of every byte at offsets
`0 ≤ j < n+64`. The contract permits arbitrary padding values and unaligned
input. `Mem` is total, so physical readability is explicitly parameterized;
the executable uses a finite input/padding arena. No n-dependent value is
truncated under this contract. There are no source stores.

[inferred] Scalar locals map to the same physical registers. Vector locals
0..7 map to v0..v7, and 8..23 map to v16..v31. Thus h1/l1/h2/nibble/e0/f0/
highBit/maxBytes/prev/err/inc/tmp use physical v16..v27, and tail masks use
v28..v31. This is the frozen image's allocation, avoiding preserved v8..v15.
The fragment has no PC or return instruction: word 195 is the function wrapper's
RET X30. An eventual word entry contract still needs image placement, immutable
code/pool, return-address facts, and the Arm64 memory-access assumptions.

## Statement-to-word table

[observed] Indices are zero-based, inclusive; byte address is `4*index`.
Names and locals below are from `Utf8Program.lean`. Empty sequences and `skip`
emit no words. The two lower-level control rows are layout-generated.

| Fragment statement / generated control | Word indices |
|---|---:|
| `vconst h1 high1Table` | 0 |
| `vconst l1 low1Table` | 1 |
| `vconst h2 high2Table` | 2 |
| `vconst nibble (splat 15)` | 3 |
| `vconst e0 (splat 224)` | 4 |
| `vconst f0 (splat 240)` | 5 |
| `vconst highBit (splat 128)` | 6 |
| `vconst maxBytes maxTable` | 7 |
| `splat prev 0`, `splat err 0`, `splat inc 0` | 8, 9, 10 |
| `andImm 3 1 (57,58)` | 11 |
| `bin add 3 0 (reg 3)` | 12 |
| `andImm 1 1 (5,0)` | 13 |
| `fullBlocks` entry guard: CMP x0,x3; B.eq tail | 14–15 |
| `loads`: base Q0, offsets Q1/Q2/Q3 | 16, 17, 18, 19 |
| `vbin or 4 0 1`, `vbin or 5 2 3`, `vbin or 4 4 5` | 20, 21, 22 |
| `umax 4 4`, `fmov32 2 4` | 23, 24 |
| `bitIf 2 7 nonascii ascii`: TBNZ | 25 |
| `ascii`: `vbin or err err inc`; `advance` | 26, 27 |
| `doWhile` ASCII bottom latch: CMP; B.lo loop | 28–29 |
| `doWhile` ASCII exit B tail | 30 |
| `nonascii.checkFour`: `check 0 prev` | 31–47 |
| `check 1 0` | 48–64 |
| `check 2 1` | 65–81 |
| `check 3 2` | 82–98 |
| `vbin gt inc 3 maxBytes`; `vbin or prev 3 3`; `advance` | 99, 100, 101 |
| `doWhile` Unicode bottom latch: CMP; B.lo loop | 102–103 |
| tail `loads`: base Q0, offsets Q1/Q2/Q3 | 104, 105, 106, 107 |
| `vconst 20/21/22/23 (indexTable 0/16/32/48)` | 108, 109, 110, 111 |
| `dup 4 1` | 112 |
| `vbin gt 20/21/22/23 4 20/21/22/23` | 113, 114, 115, 116 |
| `vbin and 0/1/2/3 0/1/2/3 20/21/22/23` | 117, 118, 119, 120 |
| tail `check 0 prev` | 121–137 |
| tail `check 1 0` | 138–154 |
| tail `check 2 1` | 155–171 |
| tail `check 3 2` | 172–188 |
| `vbin gt inc 3 maxBytes`; `vbin or err err inc` | 189, 190 |
| `umax 4 err`; `fmov32 2 4` | 191, 192 |
| `cset32 0 (eq 2 0)`: CMP W2,#0; CSET W0,eq | 193–194 |
| function return RET X30 | 195 |

[observed] Each `check input previous` expands to the following statement
table. Add the relative index to **each** start index
31, 48, 65, 82, 121, 138, 155, 172 in the preceding table. This specifies all
136 individual macro instructions without hiding any fragment operation.

| Relative word | Fragment instruction |
|---:|---|
| 0 | `vext 4 previous input 15` |
| 1 | `vext 5 previous input 14` |
| 2 | `vext 6 previous input 13` |
| 3 | `vshr 7 4 4` |
| 4 | `vbin and 4 4 nibble` |
| 5 | `tbl 7 h1 7` |
| 6 | `tbl 4 l1 4` |
| 7 | `vshr tmp input 4` |
| 8 | `tbl tmp h2 tmp` |
| 9 | `vbin and 4 4 7` |
| 10 | `vbin and 4 4 tmp` |
| 11 | `vbin ge 5 5 e0` |
| 12 | `vbin ge 6 6 f0` |
| 13 | `vxor 5 5 6` |
| 14 | `vbin and 5 5 highBit` |
| 15 | `vxor 4 4 5` |
| 16 | `vbin or err err 4` |

[observed] `pool` order and its literal-data word indices:

| `vconst` value | Pool words |
|---|---:|
| `high1Table` | 196–199 |
| `low1Table` | 200–203 |
| `high2Table` | 204–207 |
| `splat 15` | 208–211 |
| `splat 224` | 212–215 |
| `splat 240` | 216–219 |
| `splat 128` | 220–223 |
| `maxTable` | 224–227 |
| `indexTable 0` | 228–231 |
| `indexTable 16` | 232–235 |
| `indexTable 32` | 236–239 |
| `indexTable 48` | 240–243 |

## Reproduction and corpus coverage

[inferred] Run from `validator/`; all generated data and binaries go under
`utf8-fragment/raw/`, ignored by the added local `.gitignore` entry. The generator has no crate dependencies
and is compiled directly with stable rustc.

```sh
mkdir -p utf8-fragment/raw
rustc -O --edition=2024 utf8-fragment/generate.rs -o utf8-fragment/raw/generate
utf8-fragment/raw/generate utf8-fragment/raw/cases.bin
python3 utf8-fragment/image.py
lake build utf8-fragment-check
/usr/bin/time -p .lake/build/bin/utf8-fragment-check
# Or: lake exe utf8-fragment-check
# Image-only audit: .lake/build/bin/utf8-fragment-check --audit-only
```

[observed] `generate.rs` uses `std::str::from_utf8(bytes).is_ok()` for every
expected answer, including invalid and random data. Seed is `0x51cafe08`.
Each record contains category, little-endian u32 length, oracle byte, 64 padding
bytes, and logical bytes. The Lean runner executes `FragmentExt.exec` on
`Utf8Program.program`; it does not execute the Rust oracle, a hand-written
algorithm substitute, or the Arm64 semantics for the differential result.
It checks the exact x0 value 0 or 1 and treats fuel exhaustion as failure.

[observed] Length cases include ASCII and mixed-width valid content at every
length 0–200 and one invalid insertion at every byte position at every length:
20,502 logical cases. Insertions cycle isolated continuation, C0/C1, above-range
lead, FF, and incomplete 3/4-byte lead errors. Boundary cases include all 256
single-byte values and endpoint-class Cartesian products for widths 2, 3, 4
at offsets 60–68 and 124–132, both at end of input and followed by eight ASCII
bytes, plus truncated prefixes of valid 2/3/4-byte forms: 36,054 cases.
The width products enumerate 20 two-byte, 144 three-byte, and 576 four-byte
forms, including overlong, surrogate, maximum-scalar, malformed-continuation,
and out-of-range boundary classes. This is finite class coverage, not all
2^32 four-byte strings. Random cases number exactly 20,000, with lengths 0–512
and uniform bytes, ASCII, valid Unicode, and mutated valid Unicode.
All 76,556 logical cases repeat with zero, FF, and random padding, giving
229,668 fragment executions. Sources: generator and executable output.

## Phase boundary

[inferred] Phase 1 supplies syntax, executable semantics, the program and entry
contract, an exact-word producer audit, and Rust differential evidence.
Termination/fuel sufficiency, Table 3-7 equivalence, independence from arbitrary
padding for all inputs, word refinement, traced read safety, and ABI preservation
are future proof obligations. No new headline theorem, admitted proof, axiom,
dependency, or blocking gate is introduced.

## Results, costs, and verification

[observed] The complete differential passed twice: first 100.003 seconds
inside the checker (100.16 s real), then **100.692 seconds** (100.70 s real,
100.43 s user, 0.19 s sys) with exact encoding enabled. Both runs executed
229,668 records: 58,137 valid and 171,531 invalid; zero disagreements and zero
fuel failures. They interpreted 34,722,210 logical input bytes. The final run's
group counts are 61,506 length records, 108,162 boundary records, and 60,000
random records. Source: `utf8-fragment/raw/{check,final-check}.log`.
These are Studio B interpreter-check times, not artifact throughput measurements.

[observed] Physical source lines, including comments and blank lines:

| File | Layer | Program | Evidence / wiring |
|---|---:|---:|---:|
| `Showcase/FragmentExt.lean` | 80 | | |
| `Lower/Utf8Layout.lean` | 108 | | |
| `Lower/Utf8Encode.lean` | 70 | | |
| `Showcase/Utf8Program.lean` | | 128 | |
| `Showcase/Utf8FragmentCheck.lean` | | | 89 |
| `utf8-fragment/generate.rs` | | | 170 |
| `utf8-fragment/image.py` | | | 30 |
| **New source total** | **258** | **128** | **289** |

[inferred] The layer count conservatively includes the producer's current
register mapping and pool/program wrappers, not only fully allocation-generic
machinery. Fragment-only investment is 80 lines. There are 475 new Lean lines
and 675 new source lines across languages. Existing import wrappers are now
10 lines (`Showcase.lean`) and 4 (`Lower.lean`), one added import each;
`lakefile.toml` is 34 lines, with four added lines. `validator/.gitignore` is
two lines, with one added raw-directory exclusion. The documentation is separate
from source costs. Every source file is below 1,500 lines.

[observed] Commands below passed. Paths are relative to `validator/` except
the repository-root checks. Build and check output is under `utf8-fragment/raw/`.

| Verification command | Result |
|---|---|
| `lake build Validator.Showcase.FragmentExt` (via the program build) | Extension compiled |
| `lake build Validator.Showcase.Utf8Program` | Program compiled |
| `lake build Validator.Lower.Utf8Layout` | Layout compiled |
| `lake build utf8-fragment-check` | Encoder and executable compiled |
| `lake build` | Whole validator passed, 277 jobs including the new library imports |
| `rustc -O --edition=2024 utf8-fragment/generate.rs -o utf8-fragment/raw/generate` | Stable Rust build passed, no external crates |
| `utf8-fragment/raw/generate utf8-fragment/raw/cases.bin` | 76,556 logical cases / 229,668 records generated |
| `python3 utf8-fragment/image.py` | Frozen source/image hashes, 244 words, zero relocations |
| `.lake/build/bin/utf8-fragment-check --audit-only` | All 196 encoded code and 48 pool words equal the frozen image; decoder round trips passed |
| `/usr/bin/time -p .lake/build/bin/utf8-fragment-check` | Full differential passed twice, counts/times above |
| `.lake/build/bin/utf8-fragment-check utf8-fragment/raw/smoke.bin` | Final rebuilt binary: 300 records passed, 46 ms |
| `lake exe arm64-tests` | 887 positive / 57 negative decode cases, 425 execution cases, 16,448 mask cases; zero failures |
| `lake env lean utf8-fragment/raw/Axioms.lean` | All six pre-existing headline theorems report only propext, Classical.choice, Quot.sound |
| `rustfmt --check validator/utf8-fragment/generate.rs` (root) | Passed |
| `git diff --check` (root) | Passed |
| Python assertions over new sources, Markdown links, tracked changes, and axiom output (root) | Caps, whitespace, no forbidden proof constructs, links, old definitions/proofs unchanged: passed |
| `npm run check` (root) | 22/22 caps regressions, valid issues, 127 LLPs / 630 refs / zero errors; 3.47 s on first final pass |

[observed] Development build errors were resolved: BitVec has no `Max` instance
(use an unsigned comparison); Lean namespace aliases and a reserved `from`
parameter were invalid (use explicit names); one Lake command was run from the
repository root (rerun from `validator/`); image extraction initially used one
extra parent directory (corrected). An attempted process listing was disallowed
by the sandbox and was not needed. The final checks above pass. No source or
proof failure remains. The repository gate sees tracked files only; the
orchestrator must rerun after adding the eight new files. A final audit found
that the existing raw exclusions covered showcase data only, so the new local
raw directory received its own exclusion before handoff. No files were staged
or committed by this lane.

[inferred] Decisions beyond the brief: use additive instruction/statement
wrappers; make the bottom-tested loop explicit and its latch duplication a
layout rule; use a separate bit-test conditional; support N=1 run-of-ones
logical immediates only; represent UMAXV's cleared high bits exactly and use
an explicit FMOV32; add scaled Q loads and CMP/CSET32 rather than synthesize
extra words; use an explicit readability predicate over total memory; retain
the frozen ABI allocation; directly compile a zero-dependency Rust generator;
use a packed binary corpus, deterministic xorshift seed, three padding patterns,
and finite endpoint-class products for boundary sequences; add an executable
encoder and image-only audit beyond the requested mapping table. All are
inferred lane choices, not human ratifications.

[observed] Wall-clock checkpoints, read with `date -u`, all on 2026-10-24:

| Milestone | UTC |
|---|---|
| Start | 22:45:00 |
| Extensions and unchanged whole validator build pass | 22:47:45 |
| Program written and compiled checkpoint | 22:48:57 |
| First complete differential pass checkpoint | 22:52:34 |
| Final full differential with exact encoding pass | 22:54:42 |

[inferred] Open work is exactly the phase-2 proof boundary listed above.
Boundary testing uses sequence equivalence-class endpoints, not exhaustive
enumeration of all byte strings of width four. The source-to-source links and
word refinement are not justified by differential agreement alone.

[observed] End / final gate and source audit complete (`date -u`): **2026-10-24T22:56:37Z**.
