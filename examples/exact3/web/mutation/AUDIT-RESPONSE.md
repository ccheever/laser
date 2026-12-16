# Web mutation audit response

The independent review found two accepted mutations and no disagreement
with a Rust answer. All eight files remain on rung 2. The three source
files are partial and the five test files are replayed. The additional
K work moves the component frame lookup and the selection of curried
actions out of the Rust adapter.

## F1. Exact splice capacity

`test_web_mutation_splice_capacity` uses the reviewer's ordinary cycle
hook and verifies refusal at 126 bytes and the exact 127 output bytes
at capacities 127 and 128. The native matrix compares these results
against the original guard_gates body. The Wasm probe also passes the
three actual buffer sizes. The normal fixture harness can keep its
extra space. In `./check.sh negative`, changing the splice check to
`>=` fails `test_m9_splice_capacity` while its control passes.

## F2. Incomplete action rows

`test_web_mutation_action_width` checks lengths zero through nine.
Only zero and five pass. Element six is 7. A K fixed array needs at
least one record, so the replay supplies one unused write. The native
and Wasm probes use the exact empty write slice with no code, strings,
names or end offsets. Both expect -3 on [0,0,0,0,0,7]. The m13 change
to `actions.len%5>1` fails `test_m13_action_width` in the negative run.

## F3. Compiler provenance

The old manifest actually had 18 archived files and three current ones.
The current files also changed. Actions now distinguishes index failure,
the code walk uses a saturating bucket count and checks decoder progress,
and view resolves component frames. The new sweep uses two jobs, seed 1
and five faults per file. The fast stage replays compact fixed cases.
The second stage includes all fixed cases that call the file directly
or indirectly. Both stages must pass on unmodified K. Invalidated tests,
timeouts and missing reports invalidate the sample. The committed
oracle/sweeps.json stores trial results, TSV rows, compiler and Rust pins
and hashes for each implementation, selected vectors, shared and vendor
K, tools and scripts. The check reuses matching entries in a clean clone.

The first pass found two additional survivors in code/mutation_walk.lsrk
and code/view.lsrk. The routed-root case distinguishes a selected action
from a non-router initializer. The parent-bound case tries the last valid
parent and the first absent parent on both paths. Both files now reject
all five changes. Across 105 faults, 97 fail a replay and four fail
compilation. The four equivalent changes are listed in
mutation-survivors.tsv. No archived samples count toward this total.

## Other observations

* The non-carried request comparison runs the original request, quote and
  inline escape functions on a seeded generator. The plan supplies borrowed
  fields. The generator varies method, URL, body, zero through twelve
  names, controls, multibyte scalars, script delimiters, empty strings
  and a 1 MiB URL. All 499,875 bodyless and 500,125 body-bearing requests
  matched. K also refused 384 invalid UTF-8 fields. The carried branch
  remains with sources.
* A saturated bucket count removes the half-u32 cutoff. A failed write
  index returns -46. The diagnostic is tested at 31 and 32 bytes.
  `test_index_refusal` forces the index to refuse and checks both callers.
  The bridge caps initial and subsequent capacities at u32::MAX and
  retries only -1. The tests exercise arithmetic near the limit without
  allocating billions of records. An individual field above the binding
  limit still lacks segmented transfer.
* The seven files in vendor/base/007 match the newest snapshot byte for
  byte. Stage verifies and prints the match. K builds use committed data.
  Rust helper builds resolve libraries from Cargo artifact messages.
* The default check compares the entire web and dependent test runs on
  both sides, including names of failures, and checks ordered hourly
  reports and history outputs. Strict mode still requires raw success.
  A failed comparison preserves evidence.json and the diagnostic file.
  Three publication controls force missing hourly observations, a stock
  mismatch and a failed strict run in a private directory.
* The bridge sends raw use, frame and action rows. K keeps the first
  frame per use, resolves each action range and emits the body followed
  by curried arguments. `test_web_mutation_component_frames` checks order,
  duplicate frames, invalid ids and overruns. The remaining Rust
  responsibilities are listed in coverage.csv and NOTES.md.

## Integration checks

The clean archive at 47271493f0 verified 21 samples with zero new
sweeps. With RUST_TREE pointing at an absent directory, the K-only
check passed 563 cases on all three engines. Lean approved 1,911 sites
and retained 1,042 runtime checks per target. Wasm replayed 251 vectors
in addition to the two new boundary loops.

The full web suites each had 1,037 passes, 47 failures and 250 ignored
tests. The names differed. Only the linked run failed
`window::window_mode_names_tokens_with_incompatible_shapes`. Only the
stock run failed `every_mechanism_and_pair_publishes`. The dependent
suites matched with 85 passes, six failures and 21 ignored tests.
The default comparison must reject the web difference even though
the totals agree.

The window test failed 23 of 100 paired linked attempts and two of
100 stock attempts. The browser parser case passed all five paired
attempts on each side. See oracle/audit-repeats.json. The Rust-only
probes described in research.md found cached answers for obsolete
theme inputs in both failing tests. These probes use a disposable
instrumented Rust workspace. They leave the reference and the main
comparison untouched. The theme cache belongs to plan/kernel-helpers.
