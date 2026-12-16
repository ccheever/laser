# Audit response: explore

Answers `AUDIT.md` of 2026-12-15 (auditor: claude-opus-5-5, audited revision
`549c1a092f`, compiler 91ed8193). Verdict was VERIFIED WITH GAPS. Every
change below is under `examples/exact3/explore/`. No K implementation
file changed. The fixes are vectors, tests and oracle code; no finding
showed K answering differently from Rust.

Compiler for every result below: `$K_PIN` = 3214567e (update 7), crates
merged from `origin/port/exact3` at 03cc742837. Rust: rustc 1.100.1.

## Findings

| Finding | What changed | Check that now covers it |
|---|---|---|
| F1: region-size refusal of `explore_cli` untested at its boundary (M1, `m.len<64` to `m.len<63`) | New `test_cli_region_bound` (`oracle/replay.lsrk`): a 63-word region returns 99 and leaves `m[0]` and `q[5]` untouched; a 64-word region runs (returns 2, `q[5]==5`, `m[0]==64`). | Rung 2 (3 arms + wasm32) and the Pilot. M1 now fails `test_cli_region_bound`. |
| F2: schedule validation takes quadratic time | Not fixed here. The cost is in the vendored model port: each appended row walks the list to its end (`model_row` calls `model_last`). The vendored copy must stay byte-identical to `examples/exact3/model/` (the vendor gate refuses any edit), so the fix belongs to the model port. Answers stay equal to Rust. | Open. Recorded as a blocker in the lane report (R12: tables that grow quadratically). |
| F3: the refusal vector checked 3 of 14 request words (M5) | `test_cli_request_bounds` now fills all 14 words with distinct values, refuses an oversized input mid-run, and compares every word with its value before the call. | Rung 2 and the Pilot. M5 (`q[2]=1` before the 99) now fails this test. |
| M1 | See F1. | `test_cli_region_bound` |
| M2: header clear `0..<64` to `0..<63` | Recorded as equivalent in `mutation-survivors.tsv` (`main.lsrk 214`): the CLI path reaches 67 functions; their constant header indices are 0 to 4 and 37 to 39, and every other index derives from `m[0]`, which starts at 64. A run with `m[63]` preset to a nonzero pattern passed all tests. [inferred from reading; the run observed] | `audit_mutations.py` accepts it only through that line. |
| M3, M4, M6 | Already refused (auditor observed). | Unchanged tests. |
| M5 | See F3. | `test_cli_request_bounds` |
| M7: vendored `text.lsrk:136` `>127` to `>128` | Recorded as equivalent (`vendor/model/text.lsrk 136`): input is UTF-8-validated first, so the first non-ASCII byte is a lead byte of 0xC2 or more. | `mutation-survivors.tsv` |
| O1: `explore_detail(1255)` gives "Unknown tag " without the word | No change. K's trace and request parsing in the explorer reads only text K itself wrote from typed records the subject returned (request 6), as Rust's `check_record_replay` parses only `trace_text(&records)`. Neither can meet an unknown tag through the crate's API. The CLI's schedule parser, which does read user text, now has a vector for the unknown-tag case (below), and K's text there equals Rust's. [inferred unreachable] | `test_explore_cli_17` (Rust text "Unknown tag Bogus; use a version 2 tag." compared byte for byte). |

M8, M9 and M10 are in the actor crate; see `../data/actor-api/AUDIT-RESPONSE.md`.

## The remaining survivors (STEER step 2)

`kmutate FILE.lsrk --root . --run <mutation-pilot>` once for each of the six
implementation files. The pilot joins `oracle/order`, `oracle/vectors.txt` and
`oracle/faults.txt` and runs every test in the checked interpreter.

The prescribed sample (`--seed 1 --max 40`, the one `oracle/audit_mutations.py`
repeats) refused 237 of 239 at the final revision, the same rows as the
committed `oracle/kmutate.tsv`; the two survivors are the equivalent
`alphabet.lsrk 8` and `errors.lsrk 24`. Because a 40-mutant sample hid most
of what the auditor found, I also ran a wider sample (`--seed 2 --max 150`):

| File | Faults tried | Survived at start | Survived now | Now open |
|---|---|---|---|---|
| main.lsrk | 150 | 10 | 1 (177, equivalent, recorded) | 0 |
| search.lsrk | 150 | 15 | 1 | 1: line 225 |
| replay.lsrk | 150 | 14 | 2 (88 equivalent, recorded) | 1: line 193 |
| laws.lsrk | 150 | 43 | 20 | 20 |
| alphabet.lsrk | 150 | 5 | 1 (8, equivalent, recorded) | 0 |
| errors.lsrk | 39 (all) | 1 (24, equivalent, recorded) | 1 | 0 |

"At start" is revision 4c02a76333; "now" is 8c3e320cb5 for every file but
alphabet.lsrk, which was sampled again at c6b7f28847 after its vectors
were added (the vectors changed only there in between). Runs are in the
lane's `scratch/arc7/deep*/`.

Vectors and tests added to refuse them:

- Rust-answered CLI cases (`cli_cases` in `oracle/main.rs`): control bytes,
  tabs and quotes in schedule text, `mutants extra`, and an unknown life tag
  ("Unknown tag Bogus; use a version 2 tag."). `test_cli_mutants_verb`: the
  bare `mutants` verb asks the host for the process (5).
- `test_explore_process_ref`: 12 mutant-report texts through K, compared with
  the report parser cut from the Rust CLI (`MUTANTS_REF`), including the
  Rust slice panic (95).
- Perturbed subjects (`oracle/perturb.rs`): a subject that bends one reply
  in 44 ways (observation fields, verdicts, records, waits, what it shows
  afterwards, QueueFull), in every subject or only in synchronous, posted,
  first or later subjects. 40,920 runs (10 fixtures, replay and depth-one
  search), each compared with the stock Rust explorer run in a child
  process (the workspace aborts on panic): verdict, law, detail and failing
  commands, or the panic message. All equal. The smallest K transcript of
  each distinct outcome is a vector (90, with the three below).
- Three incomplete-subject replays where Rust panics ("no entry found for
  key" twice, "restored request"): K must ask the same panic request.
- Transcripts recorded while the exact-model crate's own 58 tests run,
  its 48 seeded faults included: the smallest per issue code and per passing
  fixture and mode (`oracle/faults.txt`, 57 vectors). Rung 3 regenerates
  them from Rust and the check fails if they differ from the committed file.
- Exact-region transcripts: words and scratch grow one word at a time, so the
  vector replays with the smallest regions the run accepted, and must ask for
  scratch (97) at each request where the recording grew past a size.
- Direct K tests: hash-bucket collisions (1,025 keys in 1,024 buckets),
  the row-count guard of a full region, a short region, a random failure's
  JSON, and alphabets for observations with no live owner (fallback ids).

Open (no vector, not equivalent):

- `search.lsrk:225` `if issue==99: return 97`, the scratch request of a
  breadth-first step check, and `replay.lsrk:193` `if code==99: return 97`,
  the same for the trace codec at the end of a replay. In every recorded run
  those checks need no more scratch than an earlier check of the same run,
  so the run never asks there. A test needs a subject whose step check (or
  final trace) outgrows every earlier need; I did not build one. With the
  mutant, such a run would report issue 99 instead of asking for scratch.
  (Offering a one-word scratch before each request does not isolate them:
  the explorer may rely on a scratch size it checked in an earlier call, and
  K stopped with a bounds trap.)
- 20 faults in `laws.lsrk`, where no perturbation reached a state in which
  the clause alone decides the verdict: 73 `or` to `and` (twice); 75 the
  state-change clause to `false`; 99 `width==0` to `false`; 141 `and` to
  `or`; 169 `s[1]!=0` to `false`; 213 `m[want+1]>=2` to `false`; 214
  `id!=0` to `false`; 227 `m[p+1]!=m[before]` to `false`; 232
  `m[before+2]!=0` to `false`; 298 `m[view+4]==1` to `false`; 328 `!=` to
  `==`, `==` to `!=` and the clause to `true`; 341 `or` to `and`; 382
  `m[h+3+i*9]<2` to `true`; 384 `or` to `and` and `>=` to `>`; 433 `!=` to
  `==`; 452 `m[list+3+i*9]>=2` to `true`. Each is a gap in the vectors,
  not a known wrong answer.

## Rules R9 to R13

- R9: each of the four K entries (`explore_alphabet`, `explore_detail`,
  `explore_next`, `explore_cli`) is bypassed in turn by the comparison
  stage; the check must fail on each, and did.
- R10: the adapters have no serde derive. Rust keeps argv, file reads and the
  model-test process (stated in `coverage.csv`).
- R11: a million generated inputs each for options, schedule files, mutant
  output, traces and requests (seed 731).
- R12: refusals and panics are compared as results (CLI error JSON, the three
  Rust panics, the slice panic of the mutant report). The quadratic schedule
  validation is F2, open.
- R13: explore vendors no base file. The model copy equals the published
  port byte for byte; the gate fails otherwise.

## Checks on 3214567e

`./check.sh` from a `git archive` of c6b7f28847 (no lane path; tools and
trees from the environment), macOS arm64. Evidence: `evidence.json`.

| Stage | Result |
|---|---|
| Vendor gate | 16 model files equal the published port |
| Rust vectors regenerated, equal to `oracle/vectors.txt` | 207 cases, sha256 `6ded19ab…`; plus 57 fault transcripts (`faults.txt`, sha256 `c6a6d95c…`) |
| Rung 1, `laser verify --lean` | 1,600 sites approved, 2,030 residual (unchanged from 91ed8193) |
| Rung 2, `laser test`, native-o3, ASan/UBSan, Pilot | 264 passed, 0 failed |
| wasm32 (Node) | 264 passed |
| Hand-picked mutations | 19 of 19 refused |
| Comparison | 5 × 1,000,000 generated inputs equal; 4 of 4 entry bypasses refused; the three Rust panics paired |
| Rung 3 | exact-explore 2/0; exact-model 58/0 with 48 seeded faults; fault transcripts regenerated equal; CLI binary 67/0 (13 process fixtures) |
| Cargo dependent exact-explore-engine | 95 passed, 6 failed, 1 ignored: the same six `tests/census.rs` failures as on stock Rust. So the script exits 1 |
| `oracle/audit_mutations.py` (kmutate seed 1, 40 per file) | 237 of 239 refused, equal to `oracle/kmutate.tsv`; the 2 survivors are recorded as equivalent |

The kmutate results in `oracle/kmutate.tsv` were rerun under 3214567e
because the vectors of every file changed.
