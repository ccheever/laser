# Response to the audit of the view group

The audit (`AUDIT.md`, auditor `neon`, laser `f871cbfb9`, verdict VERIFIED
WITH GAPS) confirmed the nine rows at rung 3 and listed five findings. Each
is answered below with what changed and the check that now covers it.
All counts are from the run recorded in [evidence.json](evidence.json)
(compiler `335a4d45` (update 6), `rustc 1.100.1`, Linux x86-64). macOS arm64 was not run
for this response; the two Mac findings are fixed by reading and are
covered on Linux only by the code paths they change.

## Finding 1: quadratic time and per-depth memory in the loan layer (R12)

What changed:

- `oracle/adapter/bridge.rs` no longer gives each loan whole-document
  storage. A loan starts with empty `rows`, `events` and `dst`. When K
  refuses a short loan it now names the next length
  (`cs_view_packed_step` and `cs_view_more` in `entry.lsrk`: 16, then
  doubling, saturating at `CS_NONE-1`, zero when no larger loan exists).
  The adapter grows that one buffer, restores the frame words saved before
  the step and calls again. Nothing is published until a step completes.
- The packed token text is checked for UTF-8 once per parser. The owner
  passes `validated=true` only for that same buffer after K has checked it;
  keys, names and context are still checked on every call, and the
  one-shot `cs_view_step` always checks.
- Two K writers were not idempotent under a retry and were fixed so a
  retried step writes the same rows: the pending condition stack in
  `function.lsrk` and the keyframe attribute count in `keyframes.lsrk`.
- Starting every loan empty means every differential input that needs
  scratch also exercises the grow-and-retry path. That exposed one adapter
  bug at once (an empty grouped `use` sliced `rows[3..]` of an empty
  vector), fixed in `oracle/adapter/members.rs`.

The check that covers it: `oracle/scale.rs`, run by `oracle/scale.sh` in
every check, parses five documents through stock Rust and the adapted
parser in the same process and asserts on K:

| Workload | Bytes | K ns | K allocated | K peak | Rust ns | Rust allocated | Rust peak |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| flat500 | 9,913 | 1,213,401 | 1,332,836 | 650,643 | 398,668 | 977,517 | 574,819 |
| flat5000 | 103,913 | 12,315,559 | 14,309,324 | 8,212,788 | 3,741,927 | 10,800,981 | 7,477,876 |
| literal1 | 1,048,626 | 7,506,379 | 9,451,075 | 6,295,370 | 2,674,615 | 8,399,601 | 6,295,370 |
| literal250 | 1,114,611 | 8,316,996 | 10,680,326 | 6,723,264 | 3,000,344 | 9,314,311 | 6,723,264 |
| siblings250 | 1,106,413 | 6,512,477 | 11,297,864 | 6,660,495 | 2,591,791 | 9,569,749 | 6,660,495 |

Time is the best of seven rounds; allocation is the bytes requested
during one parse and peak is the largest live heap above the starting
point, both from a counting global allocator. `flat` has that many
sibling text nodes, `literal` one 1 MiB string at depth 1 or 250, and
`siblings250` 2,000 siblings at depth 250. K is still slower than Rust,
2.5 to 3.3 times on these workloads, but now grows at the same rate;
peak storage is within 13% of Rust's, and equal on the three 1 MiB
documents.

Allocation and peak storage may grow at most fifteenfold for ten times
the nodes, and at most threefold from depth 1 to depth 250; 2,000 siblings
at depth 250 may hold at most twice the peak of 5,000 flat ones. Time is noisy
on a shared machine for Rust as much as for K, so time is judged as K's
slowdown against Rust in the same rounds, which may grow at most fourfold.
The check then rebuilds the adapter twice with each audited defect put
back and requires the size vector to refuse both:

- `revalidate` (the owner passes `validated=false`, so K rechecks the
  whole text on every step) is refused with `superlinear time: K/Rust time 55059909/502194 -> 4367611875/2482167`:
  K's time from 500 to 5,000 nodes grows from 110 to 1,760 times Rust's.
- `document-rows` (every loan again gets rows for the whole document) is
  refused with `superlinear allocation`: K's allocation
  grows from 19.5 MB to 1.82 GB.

The audit measured 17,959 ms for 5,000 flat nodes and 2.15 GB at depth
250; the same workloads now take 12.3 ms (Rust 3.74 ms) and a 6.72 MB live heap peak, the same as Rust's.

## Finding 2: unedited `check.sh` fails on macOS (thin LTO, R2)

`oracle/compile.sh` exports `CARGO_PROFILE_RELEASE_LTO=false` before the
one `cargo build` whose rlibs the drivers link with bare `rustc`; the
build moved there from `check.sh` so every caller gets it. Not executed on
a Mac in this round.

## Finding 3: `oracle/edges.py` fails on macOS (`RLIMIT_DATA`, R2)

`edges.py` sets only `RLIMIT_AS`, only on Linux, and never above the
current hard limit. On Darwin the per-case timeouts bound the stock stalls
(0.1 s for the decoration stall that allocates, 1 s for the others); the
K side always runs with a 5 s limit and must print `syntax-expected-newline`.
Not executed on a Mac in this round.

## Finding 4: unguarded heading tie-break (M4) and trial gap (M5)

Both heading attribute orders and slash-only API bases are cases
(`oracle/cases.py`, committed in b2f797d4d), and `oracle/audit.py`, run in
every check, seeds M4 and M5 into a copy and requires the copied trial to
fail on operations 20 and 30.

The auditor sampled, so the rest were found with a full sweep:
`kmutate` at its default of 40 faults per file on all 19 K files (760
faults, seed 2026, `python3 -B oracle/trial.py` as the command). 55
faults passed. A differential of each survivor against stock Rust (each
mutant built natively and run on the 502 cases, 13,142 harvested inputs,
the edge set and 100,000 generated documents) sorted them:

- The trial replayed one frame per progress transition; 16 survivors
  differed from Rust on an existing case whose frame that selection
  dropped. `trial.py` now replays every recorded frame of the operations
  a file affects.
- 17 differed only on a harvested, edge or generated input; those inputs
  are now cases. A crafted case was added for each fault Rust separates
  but no corpus reached (repeated color profiles behind descriptors and
  below line 1, a repeated theme entry in a second theme, `h12`, `x1`,
  `aria-levelx`, `roles`, `ab=1 a=2`, repeated provided names, a source
  with only `pointer` lines).
- Faults that a document cannot reach because the Rust caller has already
  matched the keyword got K guard tests on both sides of the branch: each
  head check against `expect_word`'s text (`test_cs_view_op{2,3,4,6,11,15}_head`),
  the data-declaration row guard (`test_cs_view_op15_rows`), continuation
  bytes 0x80 and 0xbf at a key boundary (`test_cs_view_key_continuations`),
  the first token as an extent and a cursor one past the token count
  (`test_cs_view_first_token`), and both lookaheads (`test_cs_view_op{7,8}_probe`).
- Faults that ignore a refused short loan trap or loop only in the
  real adapter, because recorded frames hold the final grown buffers. The
  trace now also records every refused step with the lengths it had
  (`oracle/refusals.zlib`, 2,882 replays in `short.lsrk`), and the
  trial and the three-arm request replay include them.
- Seven are the same program; `mutation-survivors.tsv` gives each reason.

`oracle/survivors.tsv` lists the 48 others, and `oracle/survivors.py`
re-seeds every one into a copy in each check and requires the trial to
fail (a fault that loops is stopped after 600 s and counted, as kmutate
counts a timeout): 54 of 54 refused in this run (six rows match two
fault sites each). Before seeding, `survivors.py` requires the trial to
pass on each of the 19 unchanged files, so a trial that cannot build is
never counted as a refusal; that requirement found two harness faults this
round (helpers glued to excluded guard tests, and the operation filter
removing the operation-7 lookahead), both fixed before this run. The
per-check `kmutate` pass (seed 1139, one fault per file) refused all 19.

## Finding 5: stale vendored base (R13)

The lead refreshed `contract/syntax/vendor/base` to snapshot 006 in
39a698bc3. `oracle/stage.py` runs `base/refresh.py` on that directory
without `--write` at the start of every check: it prints the snapshot each
file equals and fails on an edited file or one older than the newest
snapshot. This run: "4 files match 006, copied 0".

## Rerun on the current compiler

The whole check (`RUST_TREE=… ./check.sh`, about 38 minutes) passed on
compiler `335a4d45`, the pin after update 6, with `rustc 1.100.1` on Linux
x86-64:

- Lean approved 3,837 of 6,026 sites on the join and on the two-module
  graph; 2,189 remain runtime checks.
- 502 seeded cases (raw and CST), 13,142 harvested inputs and 8,644 edge
  answers equal stock Rust; K diagnoses each of the 19 inputs that stall
  Rust.
- One million generated documents per stream (raw, mixed, CST, lookahead
  and extent, bytes) agree; all 34 skipped calls change an answer.
- Three-arm parity: 7,481 tests (4,348 recorded requests, 2,882 short-loan
  replays, 216 exact and short capacities, 19 guard tests, 16 unit tests).
  Each Wasm build passed 224 extents and 4,348 requests.
- Rung 3: with the nine modules replaced, 167 syntax tests and one
  validate test pass.
- Mutations refused: 30 operation, one extent, M4 and M5, 54 former
  survivors and 19 sampled; seven equivalent faults are recorded with
  reasons.
- The size vector and both audited defects are as in the table above.

`coverage.csv` is unchanged: all nine rows remain complete at rung 3, with
no Rust doing K's work. The adapter grows buffers and converts handles; it
decides nothing.
