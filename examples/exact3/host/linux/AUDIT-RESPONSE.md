# Response to the audits of host/linux

Two independent audits ran on 2026-12-15. Round 1 (reviewer fable,
`laser` at 3b547634, compiler 2f0700f0) refuted `build.rs` and
`frame.rs`. Round 2 (reviewer opus, `laser` at 549c1a092f, compiler
335a4d45) found the port VERIFIED WITH GAPS and named two behaviour
differences at the i64 and 2^32 limits (B2, H2), four surviving mutants
and a question about partial bypass. This file takes each finding in
turn: what changed, and which stage of `./check.sh` now covers it. Every
stage named here runs in the ordinary `./check.sh` from a clean `git
archive` of the crate. The final run used compiler 3214567e after
merging `origin/port/exact3` at 03cc742837.

Final counts are in [evidence.json](evidence.json) and the section
"Check run" at the end.

# Round 1

## Finding A: K trapped where Rust answers (frame.rs)

Cause: `lx_shape` divided by the fitted radius sum before any row was
visited, so a rectangle or rounded clip with a negative width or height
reached `lx_corner` with a zero divisor.

Change (frame.lsrk):
- `lx_fit` and `lx_corner` no longer divide by a zero or negative sum;
  a shape whose radii sum overflows is marked invalid and is refused
  only where Rust would compute it (on a visible row).
- `lx_raster` and `lx_picture` compute the visible region from the
  rectangle, the clip and the frame first, as Rust does, and return
  before building a shape when no row is visible.
- `lx_span`, `lx_columns` and `lx_row` carry a validity flag instead of
  wrapping.

Covered by:
- Harvested Rust answers `review 0` to `review 8` (negative width and
  height for fill, invert, border, picture and text, and a negative
  rounded clip), replayed in K on the three laser test arms and Wasm.
- `oracle/geometry.rs`, a new stage: one million generated draws (fill,
  border, invert, text, picture) against the stock debug crate, with
  negative sizes, short pixel storage, huge text scales and the i32
  limits; a Rust panic must be a K refusal and every other result must
  match pixel for pixel.
- Linked against the K of the audited commit, this stage stops at its
  first case with `K error in draw: DivZeroTrap`. On the current K all
  million draws agree.

## Finding B: K answered where the debug Rust oracle panics (frame.rs, remote.rs)

Change: every signed operation Rust's debug build checks is now checked
in K before the wrapping arithmetic that follows, and an overflow is a
refusal (the adapter turns it into a panic):
- `lx_inner`: the radius subtractions and the inset (`lx_less_fits`,
  `lx_inset_fits`, `lx_vertical_inset`);
- `lx_raster`: the seen region, the border's bottom and right edges;
- `lx_draw_text`: each dot's offset, column shift and pen advance;
- `lx_picture`: the seen region;
- the corner cut: `rx*ry`, the row height and both squared terms, so K
  refuses exactly where Rust's i64 arithmetic overflows;
- `lx_nearest`: the right and bottom edge of the start and of every stop.

Covered by:
- `review 9` to `review 29`: the audit's examples 1 to 3 and the inputs
  on each side of each new guard (for example `rx*ry` of 1,518,500,249,
  which Rust answers, and 1,518,501,768, which it refuses).
- `oracle/geometry.rs`: one million `inner` and rectangle cases, one
  million `snap` cases, one million `nearest` cases. On the audited K it
  reports `inner case 2` (Rust panics, K answers) and `nearest case 0`.

The same rule now applies to the pointer: `lx_hit` and `lx_scroller`
refuse an edge past i32 where Rust's `intersect` and `contains` panic,
in Rust's visiting order (`test_lx_pointer_overflow`, both sides).

## Finding C: unguarded behaviours named by surviving mutations

| Audit id | Fault | Now refused by |
|---|---|---|
| m01 | weight 13.0 to 12.0 | `review 13` (Rust's choice between two stops that the weight decides) |
| m05 | pixel bound 0x4f800000 to 0x4f000000 | `review 19` (`font::pixels` of 3.2e9) |
| m06 | channel rounding +127 to +128 | `review 20` (a blend whose rounding the bias decides) |
| m12 | intersection `+%` to `+` | `test_lx_intersection_words` (the raw helper wraps; every public caller validates first) |
| m07 | `lx_cut` `<=limit` to `<limit` | equivalent; the cut is now a binary search and the parity argument still holds; see mutation-survivors.tsv |

Each of m01, m05, m06 and m12 is also seeded in `oracle/mutations.py`,
so the ordinary check proves its refusal (the "negative" stage).

## Finding D: the mutation claim was not backed by committed files

kmutate was rerun on every implementation file with the command the
README gives: a copy of the crate replays all committed vectors and
private tests on the three arms. 40 faults per file (19 for keymap),
2 jobs, about 70 to 150 seconds per fault on the shared machine.
Results: `oracle/mutations/FILE.tsv`, one row per fault. Totals are in
the table below. Every survivor has a vector or test that now refuses it
(and is seeded in the negative suite) or a line in
`mutation-survivors.tsv`.

| File | Seeded | Refused | Timeout | Survived | Survivors now refused by a vector or test | Equivalent | Only the gigabyte rows |
|---|---:|---:|---:|---:|---:|---:|---:|
| answer.lsrk | 40 | 40 | 0 | 0 | | | |
| bdf.lsrk | 40 | 25 | 0 | 15 | 11 | 1 | 3 |
| font.lsrk | 40 | 40 | 0 | 0 | | | |
| frame.lsrk | 40 | 33 | 1 | 6 | 4 | 2 | |
| host.lsrk | 40 | 40 | 0 | 0 | | | |
| keymap.lsrk | 19 | 19 | 0 | 0 | | | |
| keys.lsrk | 40 | 39 | 0 | 1 | | 1 | |
| paint.lsrk | 40 | 38 | 0 | 2 | | 2 | |
| pointer.lsrk | 40 | 37 | 0 | 3 | 2 | 1 | |
| remote.lsrk | 40 | 40 | 0 | 0 | | | |
| typing.lsrk | 40 | 40 | 0 | 0 | | | |
| Total | 419 | 391 | 1 | 27 | 17 | 7 | 3 |

These are the round-1 sweeps. Round 2 swept frame.lsrk and bdf.lsrk
again after changing them (see "kmutate after the changes").

The timeout (frame.lsrk, the cut's binary search `<` to `<=`) loops for
ever and is killed, so it is detected. The 17 survivors with new vectors
or tests are each seeded in `oracle/mutations.py` with the same fault
text, and the ordinary check requires all 147 seeds to be refused. The
7 equivalent survivors and the 3 that only a 2^30-digit bitmap row can
reach have one line each in mutation-survivors.tsv (with audit m07, 12
lines). kmutate was not rerun after the fixes; the seeded copies are the
evidence that those faults are now refused.

kmutate's line numbers refer to the implementation text that is
committed now: no implementation file changed after its sweep, only
vectors, tests and seeds were added. The sweeps ran on the compiler of
their day: frame, remote, font, keys and keymap on 9d7587d8; bdf began
on 9d7587d8 and finished after the binary was replaced by 335a4d45;
typing, pointer, answer, host and paint on 335a4d45. Following the
compiler notes for 335a4d45, the files were not swept again, because
neither their text nor their probes changed; the 147 seeds were
rerun on 335a4d45 in the final check.

## Finding E: `eq_at` with a needle that is not a literal

No change was needed: the audit saw no wrong answer. `test_lx_dynamic_words`
pins the form (equal bytes, a shorter slice, a changed byte, an empty
needle) on the three arms and Wasm, and `lx_test_font` now compares
every font vector through it.

## Finding F: the integration stage passed when an adapter returned the Rust answer

Change (oracle/check.py): every generated binding the tests visit can be
told to return a changed answer. `LX_ALTER=name` changes the return
value; `LX_ALTER=name:out` flips a bit in every element of each output
slice after K wrote it (working space such as `work` and `stack` is not
an output). For every visited binding the harvest must then print a
different row, or an unmodified stock test must fail or hang. For the
twelve bindings with direct public rows the same input row must change.

To give paint and measurement outputs a value comparison at all, the
harvest now hashes four whole frames of a page with a heading, wrapped
and aligned paragraphs, a large font, fields with a value, a placeholder
and a password, and a button whose label joins nested text. The K-backed
tree must print the same hashes as stock Rust.

One binding has no public observer: the message of a dropped `Answer`
is a Rust string literal and the plan sees only that the call failed.
The replay compares K's bytes with the literal read from the Rust tree
(`test_lx_abandoned_text`), and the evidence lists it as a constant.

Fault demonstration, the audit's fault "fb" in two forms: in a copy of
commit da7597eb2, `Held::of` and `Rect::snap` in the adapter call K,
discard its answer and return the stock Rust computation
(`oracle/faults/rust-answer.diff`; apply it with `git apply` in a copy). `./check.sh integrate`
on that copy: all 72 Linux tests and the 4 exact-windows tests pass, the
bypass stage passes, and the check then fails with

```
Changed results witnessed 106 discarded ['lx_held', 'lx_snap']
AssertionError: ('adapter discarded K result', ['lx_held', 'lx_snap'])
```

`lx_held` is one of the twelve direct bindings (its `held` rows must
change); `lx_snap` is caught by the general output perturbation.

## Finding G: evidence details

- `evidence.json` is now written by the plain `./check.sh` (mode
  `check`) on compiler 335a4d45 and rustc 1.100.1, from a `git archive`
  of the committed crate. `laser_sha256` is the binary that ran.
- `host` is the machine of that run.
- The bypass map records, for each binding, the first test binary that
  entered it; `result_use` records the witness for each binding.
- `npm run check` belongs to the Laser repository, not to this crate's
  check; it is not part of `check.sh`.

## Finding H: K and Rust differed on malformed fonts (build.rs)

Change (bdf.lsrk, oracle/forge.rs): K formats every refusal with the
text the stock build script panics with: the key name in "needs a
number", the code point in "is wider than", the `ParseIntError` kind,
the `assert_eq` left and right values, and Rust's overflow messages for
the subtraction, shift, addition and multiplication the stock script
performs. The two accepted fonts are refused (`BBX 65 -2147483648 -5
-5` now fails the subtraction as Rust does). The build driver panics
with K's text.

Covered by:
- `oracle/fonts.rs`, a new stage: the verbatim stock `build.rs` body,
  compiled with overflow checks, against K on one million generated
  fonts; the emitted source or the panic text must be byte-identical.
  It also runs rows of 2^30-1 and 2^30 digits, where `4 * len` passes
  u32.
- `oracle/fonts.txt`: 154 fonts (34 on each side of every refusal and
  diagnostic field, 120 generated) with the stock outcome. The check
  regenerates the file from the stock body and the K replay compares
  each one exactly (`lx_test_font`).
- `oracle/build_check.py` compares the panic payload of the real stock
  build script binary and the K build driver exactly for 23 refusals,
  and the emitted table for 6 accepted fonts (it used to test a
  substring).

# Round 2

## Finding B2: K answered where debug Rust panics in the corner cut (frame.rs)

Cause, as the audit found: Rust's `cut` evaluates `4*rx*rx*ry*ry` from
the left, so with `ry = 0` (a row above a round clip's own shape)
`4*rx*rx` overflows i64 for `rx` past 1,518,500,249 before the factor 0.
K's guard was `rx*ry > 1,518,500,249`, which is 0 there.

Change (frame.lsrk `lx_cut`): `if x>1518500249 or x*y>1518500249:
return -1`. With `ry >= 1` the intermediate products only grow, so the
product guard is exact; with `ry = 0` the first guard is.

Covered by: `review 30` (rx 1,518,500,250, ry 0: both refuse) and
`review 31` (1,518,500,249: both answer, 176 pixels), replayed on the
three arms and Wasm. Before the change `review 30` failed in the replay
(test 1825, K answered). Both are seeded in the negative suite, one per
side of the new guard.

## Finding H2: a font whose table passes 4 GiB (build.rs)

Cause: K's output is a u32 slice, and at the end of `lx_compile_font` an
output past u32 returned tag 10 with length 0, so the build driver
panicked with an empty message. The scan also refused a table index
past u32 at the BITMAP line, before checks Rust makes later.

Change (bdf.lsrk): the limit is now explicit and refused with the text
`the glyph table is larger than 4 GiB (4294967295 bytes), the most this
port writes`. The scan keeps a lower bound on the output (11+3*rows
bytes per pushed glyph). Once it passes the limit, rows are no longer
kept and no larger loan is requested, but every check the stock script
makes still runs in its order. The refusal comes only after the last
line, the glyph count, the range assertion and the line-height addition.
Where stock Rust panics first, K gives the same text. The coverage row
for build.rs states the limit.

Covered by:
- `test_lx_font_over_4gib`: the audit's font and a smaller one of
  2^31-1 rows are refused with the text. Fonts whose refusal Rust makes
  first (a later bad line, no glyph) keep Rust's text. The test grows
  its loans exactly as K asks, as the build driver does, so a fault that
  keeps rows would ask for an 8 GiB table and fail.
- The two fonts that Rust refuses first are curated in `oracle/fonts.rs`.
  The stock body confirms their texts; its 4 GiB row vector is reserved
  lazily, so this costs nothing.
- The limit is a parameter inside K, fixed at u32::MAX for the build
  (`lx_compile_font`). The oracle calls the same code at smaller limits
  (`lx_compile_font_within`). On each of the million generated fonts it
  compares K with stock Rust's output length: at the length the output
  must be identical, one byte under it and at a random smaller limit K
  must refuse with the 4 GiB text, and at limit 0 every refusal Rust
  makes must still come first. That is 2,387,548 comparisons, plus 234
  `fontcap` rows in fonts.txt that the K replay checks.
- Stock Rust writing a 6.4 GB table is not compared; that is the stated
  limit.

## Mutants M1, M4, M5, M6

| Audit id | Fault | Now refused by |
|---|---|---|
| M1 | cut guard `>1518500249` to `>1518501767` | `review 32`: rx*ry = 1,518,500,250 with the left side of the ellipse test fitting, so only the right side overflows |
| M4 | vertical inset `first-b` to `first+b` | `review 34` (h=10, b=-2,147,483,647: both refuse) and `review 35` (b=-2,147,483,637: both answer) |
| M5 | radius sum `+%` to `+` | `review 42` to `review 51`: each of the four sums fitted() takes, past i32 and at i32::MAX, by fill and by inner |
| M6 | `var right=x` to `x-1` | `review 33`: a row above the shape with radii (3, 0) cuts all three columns (117 pixels; the mutant gives 118) |

Each guard of the corner cut and the inset now has a vector on each side:
- the height `dy` at 3,037,000,499 (`review 52`, `53`);
- the sum `dx*dx+dy*dy` within 3e9 of i64 (`review 54`, `55`);
- each inset subtraction, with the companion width set to bring the
  second subtraction back (`review 34` to `41`).

All are seeded in `oracle/mutations.py` with the audit's fault text.
M8 is equivalent, as the audit inferred, and was already in
mutation-survivors.tsv (pointer.lsrk line 30).

## kmutate after the changes

frame.lsrk, bdf.lsrk and host.lsrk changed, so each was swept again on compiler
3214567e (40 faults each, the replay as the command). frame was swept a
second time after one redundant term was removed. The other eight files
did not change, and their sweeps are kept with the compiler they ran
under, as the compiler notes require.

- frame (final text): 3 survivors, all equivalent: lines 130 and 388
  (recorded in round 1) and 422 (`k*k` never equals 4,294,967,295).
- First frame sweep: survivors at lines 160, 213, 396 and 412 got
  vectors (`review 56` to `68`: an inner radius that overflows while the
  inset fits, a span edge past i32, text at scale u32::MAX), and the
  guard rows now compare the exact refusal value.
- bdf: 3 survivors. Line 351 (`lx_build_step` after the first step) now
  fails `test_lx_compile`. Lines 85 and 123 are equivalent.

- host (after the call table moved into K): 6 survivors.
  - Line 162 is equivalent: lx_call_take drops trailing free rows, so the last row in use always holds an id.
  - Line 10 (a busy pass that was not posted) now fails `test_lx_pass_limit`.
  - Lines 215 and 217 (which focus sources clear the ring and make the frame stale) needed a vector from Rust. A new harvest row, `focusing`, comes last so earlier row numbers are kept. It records that a page's focus() keeps the ring and that dropping a focus whose node is gone leaves the frame current. Both mutants fail its replay.
  - Lines 333 and 336 (refusing a source name that is not UTF-8, building the heap) now fail `test_lx_source_order`. The existing picture test happened to come out right without the heap.

Totals in mutation-results.tsv: 419 faults, 401 refused, 18 survived;
each survivor has a seed or a line in mutation-survivors.tsv. The
negative suite has 191 seeds and the check requires all to be refused.

## Question 1: an adapter that uses K for some inputs and Rust for others

The audit's inference was right: the result-use stage changed every
answer of a binding and accepted one changed row. It now also runs the
harvest with `LX_TRACE=name`. The binding then prints a marker on each
call, which places every harvest row that called it. For the twelve
direct bindings, every row of their kind that calls the binding must
change when its answer changes. The `lx_nearest` change now turns a
refusal into "no stop", so refused rows change too. For the other 96
bindings the same counts are recorded in `evidence.json`
(`result_rows`). Their rows often legitimately keep the old answer: a
session row does not show a changed pixel count. So the rule there stays
"the harvest or a stock test changes".

Fault demonstration: `oracle/faults/partial-answer.diff` is the audit's
fq1. `remote::nearest` keeps K's answer for one candidate and returns
the stock Rust body for more. `./check.sh integrate` on a copy of
commit 2fabcf7db8 with the diff applied: the 72 Linux tests (in both
runs) and the 4 exact-windows tests pass. The one-candidate rows (684,
685) still change, which is all the earlier one-changed-row rule asked
for. The check then fails with

```
Direct rows {... 'lx_nearest': (388, [686, 687, 688, 697, 698, 699, ...]), ...}
AssertionError: ('direct rows that kept the old answer', ['lx_nearest'])
```

Those rows are the searches with two or more candidates (raw log: lane
`scratch/fq1.log`).

## Question 5 and the base snapshot

The vendored base files were byte-identical to snapshot 007, as the
audit found; `vendor/base/SNAPSHOT` now says 007, and base_check
compares with 007.

## Not established in round 2

The audit could not finish the full check, the partial-bypass fault or
its million fonts. The full check on the final commit is in "Check run"
below. The partial-bypass fault is above. The million generated fonts
of `oracle/fonts.rs` use the lane's grammar, not the auditor's. The
auditor's grammar found H2 at case 96,273, and its first 96,272 cases
agreed.

## The partial rows: the table of outstanding calls

With the findings closed, the coordinator's next step was the files the
table still marks partial. host.rs kept the outstanding calls in a Rust
`HashMap<u64, Capability>`. K now owns that table (`lx_call_put`,
`lx_call_take`, `lx_call_count` in host.lsrk): it decides where each
call goes, whether an identity is already outstanding, when a mail
answer frees it and how many calls are unanswered. Rust keeps only the
opaque capability in the slot K names, because a capability is a native
value with no K form. `test_lx_calls` covers the table, and seeds in the
negative suite refuse faults in each function. host.rs now keeps 783 of
971 lines natively (786 before). The typed and scroll maps stay in Rust:
they are fields of the public `paint::View` type, which the
application reads, so moving them means changing that type (lane
BLOCKERS.md).

## Coverage after the fixes

coverage.csv has one row per file of the crate (27 files, 6,306
reference lines). Rows the audit questioned:

| File | Before | Now | Why |
|---|---|---|---|
| build.rs | complete/3, refusals by substring | complete/3, limit stated | K reproduces every stock panic text; build_check, fonts.rs and fonts.txt compare bytes; a table past 4 GiB is refused with a message (H2) |
| frame.rs | complete/3, refuted | complete/3 | Findings A, B and B2 fixed; geometry.rs, review 0–68 |
| remote.rs | complete/3 | complete/3 | nearest refuses where Rust panics; geometry.rs nearest stage |
| pointer.rs | complete/3 | complete/3 | hit and scroller refuse edge overflow in Rust's order |
| font.rs, keys.rs | complete/3 | complete/3 | notes now name what Rust still does |
| host.rs | partial/3 | partial/3 | K now owns the table of outstanding calls; Rust still owns the engine, the capabilities and the view maps |
| paint.rs | partial/3 | partial/3 | unchanged; Rust walks the applied scene across the face callback |

Totals by highest rung: rung 3, 22 files (9 complete implementation
files, 1,459 lines; 2 partial, 1,420 lines; 11 replayed test and
support files, 2,387 lines); rung 0, 5 untouched files (lib.rs and the
platform files, 1,040 lines). No file is at rungs 1, 2 or 4.

## Check run

Plain `./check.sh` from `git archive` of commit 155d385b2c (crate and
base snapshot only), compiler 3214567e (laser binary sha256
d4fa391d…), rustc 1.100.1, Exact3 fa6a2bcc, Linux x86-64, exit 0,
10 minutes. Raw log: lane `scratch/full10.log`;
evidence: [evidence.json](evidence.json).

| Stage | Result |
|---|---|
| Vendored base | 17 files match snapshot 007 |
| Lean build of the joined library | 1,113 approved sites, 757 residual run-time checks |
| Stock tests (unmodified crate) | 72 passed |
| Harvest equals committed vectors | 2,061 rows |
| Font vectors regenerated from the stock body | 390 rows (156 fonts, 234 limit rows) |
| K replay, native-o3, ASan/UBSan, Pilot | 2,503 passed, 0 failed, 0 entry errors (2,061 vectors, 390 font rows, 51 private tests, 1 literal test) |
| Wasm replay | 2,503 passed |
| Negative suite | 191 of 191 seeded faults refused |
| Generated text inputs | 1,000,000 per entry, 1,112,064 scalars, 499,968 malformed UTF-8, 3 metric refusals |
| Generated BDF fragments | 1,000,000 (416,286 malformed), atlas 95 glyphs and 1,710 rows |
| Generated fonts (stock build.rs body) | 1,000,000: 193,774 outputs and 806,226 refusals identical; 2,387,548 limit comparisons; 2 gigabyte rows; 2 fonts past 4 GiB refused with no larger loan |
| Generated geometry | 1,000,000 draws (163,510 refused), 3,000,000 inner, rectangle and snap cases (467,118 refused), 1,000,000 nearest (175,565 refused) |
| libm | 4,096 inputs per function |
| Build script | 6 outputs and 23 refusals byte-identical |
| Integration (K-backed tree) | 72 Linux and 4 exact-windows tests passed |
| Bypass | 112 bindings, each refused by a test when cut, 0 unexercised; `lx_compile_font_within` is oracle-only |
| Result use | 111 bindings: 76 by a changed harvest row, 34 by a failing stock test, 1 constant (`lx_abandoned`); for the 12 direct bindings every row of their kind changed (1,541 binding and row pairs) |

`./check.sh standalone` (Lean 1,113 / 757) and `./check.sh replay`
also passed from a crate-only archive of commit 8b5bf8d176 (same K
library as the final commit) with `RUST_TREE` and `EXACT3_BASE` unset (lane
`scratch/sa9/standalone.log`, `replay.log`).
