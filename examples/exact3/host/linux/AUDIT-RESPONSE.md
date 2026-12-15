# Response to the audit of host/linux

The audit (reviewer fable, 2026-12-15, `laser` at 3b547634, compiler
2f0700f0) refuted the claim for `build.rs` and `frame.rs` and found gaps
in coverage and evidence. This file takes each finding in turn: what
changed, and which stage of `./check.sh` now covers it. Every stage named
here runs in the ordinary `./check.sh` from a clean `git archive` of the
crate. The final run used compiler 335a4d45 after merging
`origin/port/exact3` at b6a8643bd7; the fixes were developed on
9d7587d8.

Final counts are in [evidence.json](evidence.json) and the section
"Check run" at the end.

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

## Coverage after the fixes

coverage.csv has one row per file of the crate (27 files, 6,306
reference lines). Rows the audit questioned:

| File | Before | Now | Why |
|---|---|---|---|
| build.rs | complete/3, refusals by substring | complete/3 | K reproduces every stock panic text; build_check, fonts.rs and fonts.txt compare bytes |
| frame.rs | complete/3, refuted | complete/3 | Findings A and B fixed; geometry.rs, review 0–29 |
| remote.rs | complete/3 | complete/3 | nearest refuses where Rust panics; geometry.rs nearest stage |
| pointer.rs | complete/3 | complete/3 | hit and scroller refuse edge overflow in Rust's order |
| font.rs, keys.rs | complete/3 | complete/3 | notes now name what Rust still does |
| host.rs, paint.rs | partial/3 | partial/3 | unchanged; Rust still owns the engine, the applied scene and their maps |

Totals by highest rung: rung 3, 22 files (9 complete implementation
files, 1,459 lines; 2 partial, 1,420 lines; 11 replayed test and
support files, 2,387 lines); rung 0, 5 untouched files (lib.rs and the
platform files, 1,040 lines). No file is at rungs 1, 2 or 4.

## Check run

Plain `./check.sh` from `git archive` of commit 34df83410e (crate
and base snapshot only), compiler 335a4d45 (laser binary sha256
883ad100…), rustc 1.100.1, Exact3 fa6a2bcc, Linux x86-64, exit 0,
14 minutes. Raw log: lane `scratch/full7.log`; evidence:
[evidence.json](evidence.json).

| Stage | Result |
|---|---|
| Vendored base | 17 files match snapshot 006 |
| Lean build of the joined library | 1,100 approved sites, 734 residual run-time checks |
| Stock tests (unmodified crate) | 72 passed |
| Harvest equals committed vectors | 2,021 rows |
| Font vectors regenerated from the stock body | 154 rows |
| K replay, native-o3, ASan/UBSan, Pilot | 2,224 passed, 0 failed (2,021 vectors, 154 fonts, 48 private tests, 1 literal test) |
| Wasm replay | 2,224 passed |
| Negative suite | 147 of 147 seeded faults refused |
| Generated text inputs | 1,000,000 per entry, 1,112,064 scalars, 499,968 malformed UTF-8, 3 metric refusals |
| Generated BDF fragments | 1,000,000 (416,286 malformed), atlas 95 glyphs and 1,710 rows |
| Generated fonts (stock build.rs body) | 1,000,000: 202,815 outputs and 797,185 refusals identical, 2 gigabyte rows |
| Generated geometry | 1,000,000 draws (163,510 refused), 3,000,000 inner, rectangle and snap cases (467,118 refused), 1,000,000 nearest (175,565 refused) |
| libm | 4,096 inputs per function |
| Build script | 6 outputs and 23 refusals byte-identical |
| Integration (K-backed tree) | 72 Linux and 4 exact-windows tests passed |
| Bypass | 109 bindings, each refused by a test when cut, 0 unexercised |
| Result use | 108 bindings: 76 by a changed harvest row (12 of them the same input row), 31 by a failing stock test, 1 constant (`lx_abandoned`) |

`./check.sh standalone` and `./check.sh replay` also passed from a
crate-only archive with `RUST_TREE` and `EXACT3_BASE` unset.
