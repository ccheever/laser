# Lists audit response

The Linux audit at `57ddbe47c` refuted the earlier completion claim.
Commit `6c1fe05a0` marked all three rows partial during repair.
The audit inputs are in [oracle/audit.rs](oracle/audit.rs) and the
committed expected transcript is [audit.xz](oracle/audit.xz). The
gate builds this program against the pinned Rust crate and again
against the adapter, then compares both outputs with the transcript.

## F1 · LaneItemList Debug

The pre-fix comparison printed a flat list for E25, even for a single
item with fields 1, 2, −3 and 4. The reference starts with
`LaneItemList { chunks: [[LaneItemRecord`. K now writes the list and
chunk delimiters, field labels, signed decimal numbers and length.
The adapter passes each piece to the formatter. The transcript checks
compact and alternate formatting at lengths 0, 1, 64 and 65. K replay
checks the one-item bytes, chunk separators, indentation and a short
output buffer.

The auditor also checked ChildList Debug. Its old Rust formatter
matched those values. K now renders the child record and list syntax
as well, including signed coordinate limits and the largest fragment
ID. The transcript compares both forms at 0, 1, 2, 5 and 33 children.
The Rust formatter only receives the resulting UTF-8 pieces.

## F2 · Snapshot readback

The former adapter selected a Rust value using the K slot alone.
Every read now uses `la_lists_snapshot`, `la_lists_checkpoint` and
`la_lists_saved_item` to call `la_lanes_record`, `la_lane_checkpoint`
and `la_lanes_snapshot_item`. The adapter materializes all fields from
K values and checked spans, including track arrays, signed positions,
checkpoints and item lists. The first reconstruction passed value
comparisons but failed the new `Rc::ptr_eq` test. The adapter now
preserves the supplied identity only when `la_lists_reuse_identity`
confirms that the complete decoded value agrees, including logical
items across differently laid-out heaps. Otherwise it returns the
decoded value. Every removal path drops the associated identity.

The new Rust cases distinguish 40 generations of the same node, check
replacement and removal, inspect an outstanding reader and cover
`usize::MAX` as checkpoint data. K tests also retain a replaced slot,
reject malformed spans, and read items after mutating the original loan.
The gate corrupts the snapshot copy in an executable mutant and skips
each read binding separately in the adapter replay.

## F3 and F7 · Child release and publication

The first K replay of a cloned one-child list at x = 1000 with fragment
7 failed with `entry failed: Native(1)`. K now returns no chunk before
reading any inline word as a pointer. Like Rust, the cursor retains
its count. The K test covers zero through four children and checks
reclamation. The private Rust check exercises the same one-child
cursor through the adapter, including directory disposal.

`ChildList::give` now flushes the outstanding mutable point before
transferring ownership. The [private probe](oracle/adapter/private.rs)
writes through IndexMut, calls give directly, then reads a fresh clone.
This forces the value to cross the K boundary without an intervening
hold or getter. The original publication suite remains unchanged.

## F4, F5 and F6 · Surviving mutants

| Audit ID | Check added |
|---|---|
| M12 | Change only writing direction. Compare equal and unequal spaces through the Rust adapter and directly in K. |
| M8 | Change only span from 2 to 1. Vary each of the other three lane fields independently too. |
| M1 | Use inactive MinContent payloads 99 and 44, check equality and hashes against zero, then activate the payload. |
| M6 | Attempt a push with count 0xffffffff. Verify refusal, unchanged count and untouched allocator before an ordinary push. |

All four edits are mandatory in [the focused gate](oracle/mutate.py).
M9 only changes a capacity hint carried between directories. The
[exceptions table](mutation-survivors.tsv) records its use and the
other equivalent edits.

## F8 · Scale and space use

* Interner ID and value directories now double and rebuild from live
  slots. Each uses a mixed 64-bit key before bucket selection and
  resolves collisions by exact comparison. K keeps stable IDs and
  payloads, and releases dynamic indexes at the last removal.
* A growing hash index selects lane records by full node and generation.
  Independent iteration links support enumeration and single removals.
  K reserves space for both the payload and any growth before publication.
* The Rust projection map holds a lazy typed view for each live ID only.
  Last release removes the entry. K still decides presence, payload,
  reference counts and final release.

Checks exercise 2,048 distinct Rust space inserts and removals, 300
direct K insertions with high-word keys and collisions, multiple lane
resizes, short growth loans, exact rollback and final reclamation.
Large `with_capacity` hints now reserve lazily in K. The 64-bit Rust
case constructs a list with a hint of 2^32. Actual stored data still
uses the lead's u32 word offsets. Collision chains, free-list scans and
snapshot copying can still be linear. No latency guarantee follows.

## Gate and scope

`./check.sh` takes its toolchain, output directories and Rust reference
from the environment. The replay uses committed K and vectors. The
standalone build requires no Rust checkout. Cargo resolves artifacts
from JSON under the pinned offline lockfile. The test counts come from
the processes. The adapter instruments each generated lists binding
in scratch and returns an empty answer in one binding per process.
Every such process must fail or differ from an unmodified Rust stream.
The benchmark uses the ordinary binding.

These modules have no text grammar, serde decoder, floating-point
result or platform math entry point. Break tokens are opaque bytes.
The tests compare exact words and include failure paths, large hints,
short buffers, edge counts and stale IDs. The lead provides the only
copy of shared records, core and vendored units. All other layout
groups remain Rust in the consumer tests.

## Verification

The [report](REPORT.md) and [evidence](evidence.json) record the
compiler, Rust pin and per-stage results. The new
[kmutate sample](oracle/kmutate.tsv) uses seed 23 and 55 attempts
per production file. K rejected 214 of 220. The six equivalent edits
are the two allocation size checks, two free-list conditions, the
header-only ID probe and an unused write to a new child chunk. No other sampled edit survived. The earlier
coverage mismatch in the lengths group was resolved by the lead.

I also rebuilt the native adapter against four separate faults in
scratch. Each fault failed the same recheck used by the full gate
before Cargo ran the consumer suites.

| Fault | Observed rejection |
|---|---|
| M8, omit the span comparison | Expected `equal false`, got `equal true` |
| M12, compare only the first 36 words | Expected `direction false true`, got `direction true true` |
| Write zero for every snapshot payload word | The `Rc::ptr_eq` assertion failed |
| Omit the flush in give | The pending write reached an already published list and panicked with `a list written alone` |
