# Core tools research

## Context

The scope is the seven Tools rows of the Core plan. LLP 0041 §Parallel
handoff and LLP 0041.004 §Conversions govern the join and fixed widths.
LLP 0037 §Results and decisions motivates checking both bytes and lengths.
The directory and layout graph examples separate reservation and publication.
Here the caller discards an unpublished pair on failure. No shared layout
change or language proposal so far.

## Clipping

The shared Data primitives and text provide UTF-8 validation and copy.
K computes the common boundary, backs up over continuation bytes, and
clips each side separately. The harness compares every byte with Rust,
including the 768-byte boundary and an unequal pair of four-byte scalars.
The Rust inputs come from content_difference, row presence diagnostics
and the shallow comparison, augmented by generated text. No save replay
claim at this checkpoint.

Measure a pair with a long common prefix, alternating the order of
optimized Rust and native K batches. Retain raw times and maximum RSS.
This baseline includes UTF-8 validation and making two owned results.
It cannot establish integrated parity.

## Order and activity

The order cursor names both copies and holds the event and tick positions.
Its adapter requests the actual simulations from History, including their
own copy mode and order-dependent faults. The differential uses FirstMessage
and Drift, the latter with the first mismatch at tick 78. Detailed game
execution still uses the original Game callbacks. A 16-command output buffer
keeps the cursor in a K row. K stops at the next save comparison or
completion. The host can unwind while dispatching a request. It drops
the remaining requests and both copies together. One-slot batches,
splits within both input sequences, a skipped emission and a final
tick mismatch have private tests.

Why consumes raw Store marks and running deadlines. K selects the
revision, counts all changed rows, keeps up to eight live entities in
order and groups inputs across interleaved argument changes. For a
running track it resolves the first matching registration id and
returns a scope and a key ordinal. The Rust bridge packs scalar fields
and materializes the static name and original Rc. It still makes one
temporary row per mark, including rows beyond the eight returned.
Cargo reports “method `activity` is never used” in the disused engine
helper. That file belongs to another group.

The first seven paired batches in bench.csv favor Rust. Peak RSS includes
the process launcher and runtime and does not resolve small allocation
differences. K validates input and the host validates both outputs. Rust
takes already validated Strings. These measurements include the boundary.

## Warning and watch storage

K appends variable size rows to lent storage. Exhaustion publishes no
new suffix. A hit changes just the count, with saturation. K chooses
the serial and lookup, maintains directory order across removal, and
renders before and after directly into its detached suffix. A Rust
mirror supports the reference API's borrowed typed slice and stores
static source locations. Watch storage is separate from save state.
The harness checks the intermediate values before drop and despawn
by stepping another simulation with only the preceding events.

GcToolsSubscription now owns the header endpoints, committed length
and change count. Selection scans the numeric directory, reading
fallback presence only on request. GcToolsWrite lends resource flags
together. K advances the streaks only as far as the next required
encode so later rows remain unchanged if a resource codec unwinds.
GcToolsRead supplies the dependency discriminant and payloads.
K writes source locations and debug text, tests consecutive ticks,
checks overflow and decides whether to publish a site. The overlay
preserves the engine's own source coordinates for PresentOutside.

The Data view needs the current u64 decimal signature. History still
supplies a u32 version in the flat join. oracle/project.py isolates
Data view and base shortest-decimal helpers under Tools names and
reuses Core's reader and codec. The vendored originals are unchanged.
The private projection is committed for Rust-free builds.

## Saved differences

K parses both saves with Core's actual Saves reader before selecting
a section. It can stop to request more workspace or an ordered retained
comparison. Shape traversal uses the Data projection with an explicit
subtree root for map keys. The resource walk keeps separate hollow
budgets and restores text and field cursors on a sibling. The row cursor
skips whole equal empty spans. Differential coverage includes the three
content registrations and the live argument priority case. The new
GcToolsAnswer combines result ranges, decode offsets, section and field
path. gc_parsed_section supplies compressed section data from the lead
projection. The adapter no longer reparses both saves with Parsed.
K also resolves registration ids and renders the section name. Typed input
extensions, page callbacks and mapping raw parse failures to public
Rust errors still use the host.

## Integrated evidence

The final comparison uses an offline Cargo build of the unmodified
reference at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The
adapter build starts with a fresh copy. It compares all Core and
Scenario test sources with the reference before compiling. Its
generated bindings support an omission control for every entry
used by the adapter. Each selected binding reports omission before
the foreign call and returns an error. Require one failed test and
the name of the omitted entry. Check the same focused positive
set against stock and adapted builds and trace each assigned case
independently. A call during setup or gathering counts as a call.
For example, the deadline test reaches the tick hook. That trace
does not establish that K owns look deadlines.

The replay regenerates 117 stock observations. They cover 27 pairs
of strings, 22 order observations, nine wake observations, 12 watch
changes, eight warning, tie and streak observations and 39 pairs of
saves. Another 21 private checks exercise capacities, malformed values,
directory and cursor state. The independent selector follow-up uses
three more Rust comparisons. All 141 cases run in laser test and
in release Wasm. Each added file also has a smaller test program run
in all three arms and development Wasm. The detail program reuses
selected stock saves. Their executions overlap the main corpus. Fixed vectors are a projection. The original 41
tests in the adapter supply the full sequence of stimuli.

The seeded generator runs one million iterations. It compares first
section and refusal class on each of four selectors, including the
retained entry points on saves without paged state. It visits all 256
initial shape tags, varies nested options, corrupt sizes, missing bytes,
capability names, invalid UTF-8, line breaks and control bytes.
There were 437,505 save refusals and 551,985 refused watch renders.
Each iteration also checks text and entity data for an allocator and
a component row against a Rust save comparison, an argument value
under zero to nine options, and a rendered or refused watch loan
against Rust Shape::render. The deep answer check also compares
rendered sides, field paths, capability bytes and applicable error
offsets and identifiers. Both floating-point widths run with raw
positive and negative zero, positive and negative infinity, quiet
and signaling NaNs, a subnormal and seeded finite values. The outputs
are bytes or refusals. No floating-point result crosses the ABI.
The pinned Game Data generator also rebuilds the escape table for
every Unicode scalar. The generator does not exhaust all
registered shapes, compressed bodies, retained page layouts, diagnostic
strings or 32-bit allocation limits. It uses the native library.

## Faults and controls

The baseline rerun on 3214567e reported 918 Lean-approved sites and
659 residuals on each target. Core passed 887 with 19 ignored, Scenario
passed 68 and the 41 assigned cases reached K. Before consolidation the
adapter used 32 distinct bindings. The current manifest fixes the 24
remaining required entries independently of call discovery. The
control rejects a missing entry even if the corresponding stock Rust
test passes. It records only successful native completions.

The fixed corpus refused 237 of 250 sampled faults. Four more changed
the first section for a same-size different shape, a shorter right
capability table or a changed ordinary resource. The three follow-up
cases reject those exact edits on every run. Nine equivalent mutations
are explained individually in mutation-survivors.tsv. All 17 hand
chosen changes to the implementation produced failing K tests.
The cache seals compiler, selected declarations, production sources,
vendored helpers, test source, vector inputs, replay scripts and
result bytes. Both the selector follow-up and the 17 targeted edits
run independently of the sweep cache.

The unchanged ten files retain their original sealed compilation unit
on this same pin. The five added files use per-file receipts and
two-job sweeps with fast Wasm refusal followed by native tests for
survivors. Of 74 additional faults 73 were refused. The remaining
subscription lookup cannot equal its own table length. See
mutation-survivors.tsv for its argument. The totals cover a sample
of possible faults. No file claims exhaustive branch coverage.

Earlier development checks exposed the following failures.

* Core test registration first rejected the default executable with
  “error: Bun 1.3.14 is older than the pinned Bun 1.4.5”. The adapter
  now discovers the pin from the reference package and prepends the
  matching installed binary when available. It runs the original test.
* The first five-file adapter gave “test result: FAILED. 557 passed;
  2 failed; 17 ignored” in the suite target. The two hier::reads checks
  printed “the crate's public free functions are” including the extra
  pair ("labels", false) and “refused, but not because” followed by the
  expected engine marks diagnostic. A helper needed only by the parent
  now has parent visibility. Both original tests pass.
* The first omission probe stopped at “AssertionError:
  ({'gc_tools_pair_text'}, set())”. The probe now includes an identity
  difference as well as an input extension and an allocator difference.
* The first generated run hit “UnknownStorage { id:
  11865584240307470336, storage: 59 }”. A shifted declaration can
  produce a storage refusal. The oracle now compares that public class,
  duplicates and content storage errors too.
* An early projection omitted gd_variant_id. The standalone manifest
  now includes the shared digest and codec providers. Development
  sweeps whose unchanged control failed during harness edits were
  discarded and repeated with the same passing control.

* A comment ahead of the next declaration leaked into the previous
  selected block. “AssertionError: detail needs a new sweep” identified
  the changed hash. The comment now belongs to its own declaration.
  The original fingerprint matches byte for byte.
* The first warning adapter failed to build with “consider borrowing
  here” and “could not compile `exact-game-core` (lib) due to 1
  previous error”. The generated binding takes &GcToolsRead.
* The first activity mutation control failed with “unknown method
  `as_mut_slice` for this receiver”. Separate short arrays now test
  record capacity. See BLOCKERS.md for the reduced expression.
* The first detail sweep reported four survivors. The added inputs
  exercise compressed and short buffers and input extension layout.
  The first trial run reported “16 seeded, 14 refused” on the
  nonempty buffer precondition. A one-command test and native invalid
  loan checks now exercise both sides of the nonzero length contract.
  Both revised sweeps refused every sampled mutation. The initial
  subscription run reported “16 seeded, 14 refused”. A short-owner
  capacity test now rejects the missing guard at line 27. The remaining
  lookup comparison is equivalent for all admitted directories.
* During review the adapter's own Location::caller was on line 214
  instead of line 134. Its source prefix now preserves line and column.
  A separate live comparison includes those coordinates and all the
  other fields of the actual warning.

## Cost and limits

Seven alternating pairs of 10,000 long-prefix calls produced medians
of 16.900 ms in Rust and 170.777 ms in K. The median of paired
K/Rust ratios was 9.72. Child peak RSS was 20,736 KiB in both arms
for every pair. These are shared-machine measurements, including
the launching process's memory floor. They say little about the
memory of an individual watch or warning. The full tools workload
has no speed or memory parity claim.

The repeat in bench-steer.csv used the same clip loop with the new
library. Median times were 11.388 ms for Rust and 177.025 ms for K.
The median paired ratio was 15.92 and both arms reported 21,504 KiB
peak RSS. The original loop is unchanged. The two samples come from
a shared machine under changing load.

The K library verifies and builds independently of Rust. The
simulation adapter still needs the live external owners and typed
representations listed in NOTES.md. In particular it obtains the
registered page comparator and reads typed pointer extensions. K chooses the first unequal extension from host-supplied
typed equality bits. Static location references, game execution,
typed watch mirrors and the simulation's allocation and panic policy
remain host work. Replacing the complete Core owner requires the
shared bindings described in the handoff. All source rows stay partial.

## Joined check

The lead manifest at 31a620780c now resolves 325 sources including
the 15 Tools files. I ran python3 -B ../oracle/join.py in scratch,
then laser verify joined.lsrk --lean --json --target=native64.
The report returned ok, lean_certify_ok and 10,135 approved sites out
of 18,278. This separate aggregate verification checks link names,
types and proofs. The integrated Rust suite uses the isolated Tools
library. It does not claim that every other Core group was substituted.

For the independence control I unset RUST_TREE, selected fresh target
and cache directories and ran ./check.sh build. Both outputs matched
the integrated run byte for byte. The aggregate whitespace inspection
also flags 19 terminal empty TSV fields and two spaces in the hashed
vector script. The TSV columns are part of the oracle format.
