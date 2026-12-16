## For the lead

Physical counts now pass groups.inventory() for all nine groups. On
2eb275736a, groups.joined() stops at
`production sources missing from joined program: ['itemize/buffer.lsrk']`.
Please add that owner to itemize's native manifest. Selection includes
flow/items.lsrk for the producer build. Both selection owners are listed
in native.txt.

* **PreparedCore and CachedRuns in lines.rs (1,210 lines).** TeCoreLease
  counts references. It cannot resolve the actual PreparedRef payload or
  transfer the final Vec<CachedRun> to FragmentArena.retire_values. Public
  DerefMut exposes this vector. Please publish a prepared-owner lookup
  and a typed final retirement operation. TeRunRange now drives intrinsic
  clipping. TeRunSafety and the box stack belong to itemization.
  Selection needs a query for CachedRun.line_source including style,
  joining edges, features, glyph indices and shaper capabilities.
* **Paint and shaping in lines.rs and lines/balance.rs (214 lines).**
  TePaintTrim consumes a completed TeEndCursor. It lacks a continuation
  for the remaining PaintJob phases and a way to collect the Line.
  TeShapeWait lacks a provider operation to submit the actual shape,
  resolve its glyphs and drop them on cancellation. Please expose job
  creation, poll with shared budget, result and release keyed by the
  prepared owner. Selection already stores completed placements.
* **Exclusions and selection.** The band table consumes intervals from
  Exclusions. The balance poll API consumes candidate pairs from an
  arbitrary Box<dyn BalanceSearch>. Neither invokes or retires a Rust
  callback. Please supply host callback registration, poll and drop
  including suspended measurements. See repro/provider.lsrk and
  repro/borrow.lsrk.
* **Bounds.** TePlacementSpan counts all tags together in a u32 arena.
  Independent Rust vectors can in principle exceed that aggregate.
  Please provide segmented span IDs for very large batches. The adapter
  transfers one placement at a time and preserves wide source offsets.

## Compiler reproductions

Run from selection with the pinned compiler. These are isolated limit
probes, excluded from the implementation and passing test manifests.

* `laser check repro/borrow.lsrk` gives LSR1001 for a stored slice.
* `laser check repro/provider.lsrk` gives LSR0105 for an exported callback.
* `laser test repro/bits.lsrk --target=native64 --json` reports one failed
  case on all three arms. A noncanonical NaN loses its payload in the
  f64 round trip. The production owner retains the u64 representation
  for exact transport. Its separate round-trip test passes.
