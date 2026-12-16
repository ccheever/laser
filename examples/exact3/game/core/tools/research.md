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
execution still uses the original Game callbacks. Why reads the engine's
activity and running iterators. K handles fault selection, grouping and
the waiting cut. Static names and typed owners remain in the Rust report.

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
content registrations and the live argument priority case. Typed input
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
in release Wasm. Fixed vectors are a projection. The original 41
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
against Rust Shape::render. The generator does not exhaust all
registered shapes, compressed bodies, retained page layouts, diagnostic
strings or 32-bit allocation limits. It uses the native library.

## Faults and controls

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

## Cost and limits

Seven alternating pairs of 10,000 long-prefix calls produced medians
of 16.900 ms in Rust and 170.777 ms in K. The median of paired
K/Rust ratios was 9.72. Child peak RSS was 20,736 KiB in both arms
for every pair. These are shared-machine measurements, including
the launching process's memory floor. They say little about the
memory of an individual watch or warning. The full tools workload
has no speed or memory parity claim.

The K library verifies and builds independently of Rust. The
simulation adapter still needs the live external owners and typed
representations listed in NOTES.md. In particular it obtains the
registered page comparator and reopens parsed views after section
selection. K chooses the first unequal extension from host-supplied
typed equality bits. Static location references, game execution,
typed watch mirrors and the simulation's allocation and panic policy
remain host work. Replacing the complete Core owner requires the
shared bindings described in the handoff. All source rows stay partial.

## Joined check

The lead manifest at 31a620780c now resolves 320 sources including
the ten Tools files. I ran python3 -B ../oracle/join.py in scratch,
then laser verify joined.lsrk --lean --json --target=native64.
The report returned ok, lean_certify_ok and 9,998 approved sites out
of 18,041. This separate aggregate verification checks link names,
types and proofs. The integrated Rust suite uses the isolated Tools
library. It does not claim that every other Core group was substituted.

For the independence control I unset RUST_TREE, selected fresh target
and cache directories and ran ./check.sh build. Both outputs matched
the integrated run byte for byte. The aggregate whitespace inspection
also flags 19 terminal empty TSV fields and two spaces in the hashed
vector script. The TSV columns are part of the oracle format.
