# Response to the independent audit of f871cbfb9

The audit (reviewer `neon`, 2026-12-15) judged revision f871cbfb9 on
compiler 2f0700f0 and found VERIFIED WITH GAPS. This file answers each
finding against the tree as it is now, on compiler 335a4d45 (update 6), and names the
check that covers it. Every check named here runs in `./check.sh`
unless it says otherwise.

## Finding 1: quadratic head walk and JSON linking (R12)

Both quadratic paths found by the audit are now linear.

- **head walk.** The adapter still appends one reply and resubmits the
  tape, because K takes no callback. K now saves its step in the
  output words dst[16..32]: a check word with the mode, the scratch
  width, the tape position, and each mode's loop state (the outer
  DFS's top, hidden route and depth for head_of; the id and path for
  inactive_of; the phase, lists, panels and tab cursor for
  tab_panels). A resubmission resumes there and reads only the new
  reply. A dst shorter than 32 words, a changed width or a changed
  mode starts over, and a finished walk clears the mark. (head.lsrk
  `kh_resume`, `kh_mark`).
- **JSON.** gr_json linked each child by walking the parent's list
  and sorted object keys by insertion. json.lsrk is the same parser
  as `kh_json`, with a tail pointer per open container and a stable
  bottom-up merge sort of each object's keys on close, keeping the
  last duplicate as serde does. Every caller in the crate uses it.
  vendor/grants is unchanged.

Checks:

- `oracle/generated/scaling.rs` times stock Rust and K on head_of
  over a chain of N views and decode over N spans, for N = 1000, 2000,
  4000 and 8000, keeping the best of five runs. It fails if K grows by
  16x or more for 8x the input (quadratic is 64x). The run recorded in
  evidence.json gave K 7.97x for head_of and 8.40x for decode, with
  Rust at 10.01x and 7.83x. Two earlier runs on the same compiler gave
  K 4.73x and 5.95x (quiet host) and 7.52x and 12.72x (loaded host).
- Each head, inactive, tabs and covered vector is also replayed by
  `kh_resubmit` (oracle/frame_check.lsrk), which submits one reply at a
  time as the adapter does and must give the same 16 result slots.
- Private test 12 runs `kh_same_json` on 16 documents: kh_json and
  gr_json must give the same result, diagnostic, storage use and every
  reachable node's twelve cells.
- oracle/mutations.tsv rows `inactive,covered path=ck[20]`, `tabs
  used0=ck[25]` and `head top=dst[19]` corrupt a resumed field and
  must be refused.

## Finding 2: mutations m7 and m8 survived (R5)

- **m7** (`design.lsrk` `num[0]>65535: break` to `>65534`). Vectors now
  include the type tokens `65535 12px A` and `65536 12px A` on
  design::shape, and the generated `shape` entry point picks weights
  `65535` and `65536`. oracle/mutations.tsv row `shape num[0]>65535:
  break` must be refused.
- **m8** (`roles.lsrk` `if accent and not web: continue` to `if false`).
  Vectors now include face_color and role_colour on
  `var(--exact-accent, Canvas)`, `var(--exact-accent, -exact-label)` and
  `var(--exact-accent, var(--exact-linktext))`, and the generated colour
  pick list includes accent fallbacks. Row `color,role if accent and not
  web: continue` must be refused.

The audit's point was that these were samples. `kmutate` then ran on
every implementation file (below).

## Finding 3: stale vendored base (R13)

All eighteen vendor/base files are snapshot 006, which also brings the
linear `base_link`. check.sh runs `python3 ../../base/refresh.py
vendor/base` before anything else, and the check fails if a vendored
file differs from the newest snapshot that contains it.

## Finding 4: private colour math in vendored Motion (R8)

Not changed here, and reported in BLOCKERS.md. The seven functions are
in vendor/motion/vendor/color/{math,trig}.lsrk, which are byte-identical
to examples/exact3/motion/vendor/color, the copy this crate vendors
unchanged. The Rust colour crate calls `libm = "=0.2.16"` and the K
files are its reductions. Moving them to base/libm is a change to the
colour and Motion lanes' code. In this crate they are reached only for
linked wide colours, which the Rust process here never links (the
audit's 4,000 wide and color-mix keyframes were refused by both sides).
The bridge row stays `partial` and its note now names this.

## Finding 5: x86-64 tie constant joined on every host

oracle/source.py now joins `vendor/svg/color/platform_x86_64.lsrk` on
x86-64 and `vendor/svg/color/platform.lsrk` elsewhere, as
svg-parse/join.sh does. evidence.json records the host and the
joined library's hash. This lane can only run x86-64.

## Independent mutations m1 to m8

m1 to m6 were already refused. m7 and m8 are refused as above.

## kmutate on every implementation file

`kmutate FILE --root . --max 25 --seed 7 --jobs 2 --run "python3
oracle/probe.py FILE"` ran on each of the 23 implementation
files. The probe joins the copy's K and replays every committed vector
group that reaches the mutated file, plus the private tests.
activation, decorations, design, head and paint changed after their
first sweep (resume and the JSON linking), so they were swept again and
their rows replaced. mutation-results.tsv holds the result: 532 faults
tried, 460 refused, 6 timed out (kmutate counts a timeout as refused)
and 66 accepted. Thirteen files ran under compiler 91ed8193; wake,
writer, json, schema and the five re-swept files under 335a4d45; uses
while the binary changed. Each accepted fault now has one of:

- **A refusing row (51 faults).** oracle/mutations.tsv names the fault
  and the vectors or private test that must catch it. Every
  `./check.sh` and `./check.sh k-only` applies all 230 rows and fails if
  one passes. The new rows came with new inputs: the optional header
  fields and the dangling derive index (structure), units operands
  before Measure, timeline and decoration-literal boundaries (scan),
  style tables with object rows and edge numerals and the f64 bits
  serde stores (styles, style_bits), plan-style setter results and
  platform colours (plan_style), typeface tokens, a second edit sequence
  on a fresh plan (edits), system roles named by exact name (color), a
  ten-route tab panel (head, tabs), and private tests 13 to 19.
  The replay also sweeps every scratch width for head, inactive, tabs
  and covered, every smaller scratch for decoration literals, and every
  short destination for the json, tokens, batch, snapshot and notice
  writers. The second head sweep found four faults that switch resume
  off or leave a stale mark. The answer stays the same, so only cost
  would show them. kh_resubmit now also requires the mark after each
  request and no mark after a finished walk, and private test 19 checks
  kh_resume's conditions.
- **An equivalence line (14 faults).** mutation-survivors.tsv says why
  the changed program is the same program: the guard is unreachable for
  any input the callers can give (for example kh_json refuses every
  document base_accept refuses, which private test 17 checks on 59
  boundary documents), or both branches return the same value. Four
  further lines cover the pending-request guard of head.lsrk at lines
  138, 166, 179 and 194, faults of the first head sweep and its
  rechecks.
- **A hang (1 fault).** debug.lsrk 22 (`cp==KH_NO` to `false`) makes
  kh_debug loop on an invalid byte. kmutate counts this as refused. It
  has no row because it would hang the check.

Three old rows had gone stale and were fixed: `scan:19` had named the
wrong vector since a5825254d, the `covered` pattern matched twice once
resume added `if covered: mode=3`, and the tabs fault in head.lsrk is
caught by head rows rather than tabs row 13.


## Coverage

coverage.csv is unchanged in shape: seven Rust files, 3,076 lines, all
at rung 3. Five are complete (1,712 lines) and bridge.rs and
decorations.rs are partial (1,364 lines), for the reasons in
BLOCKERS.md. json.lsrk is now listed for every row whose K parses JSON
(activation, bridge, decorations, design and uses), the head note
describes resume, and the bridge note names the Motion colour math.

## Portability (STEER step 3)

check.sh names no lane and no absolute path. It takes `LASER`,
`LASER_LEAN_CHECK`, `CARGO_TARGET_DIR`, `LASER_CACHE_DIR` and
`RUST_TREE` (default `EXACT3_BASE`) from the environment. The schema
constants, plan layout, role aliases and Unicode Debug ranges are
committed K, so `./check.sh k-only` builds and tests the K with no Rust
tree.

`./check.sh k-only` now also replays the committed oracle/vectors.tsv
and private tests on three arms, refuses every mutation row and runs the
suite as Wasm. A `git archive` of 13cb76205 was extracted outside the
checkout and run with RUST_TREE and EXACT3_BASE unset and a fresh
CARGO_TARGET_DIR. On 335a4d45 it joined the same K (SHA-256 7e1148e5),
Lean approved the same 3,890 of 6,730 sites, 1,123 cases passed on three
arms and in Wasm, and all 230 rows were refused. The full check passed
in the lane checkout.

The machine's pin moved to 3214567e (update 7) at 00:26 on 2026-12-16.
The same archive passed under that binary too, with 3,894 approvals.
After merging port/exact3 again, the full check passed on 3214567e with
no change to the K (3,894 of 6,730 approved, 1,123 cases, 230 refused),
and evidence.json now records that run.
