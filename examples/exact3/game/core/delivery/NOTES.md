# Joining delivery

Start with base/join, including GDSip, text and types exactly once.
The manifest here excludes tests, harness code and the base.
History owns the lifetime check, tick policy and fork fault switches.
Saves retains pending streams separately from the emitted digest.

## For the lead

The combined prelude still uses base/data.join. Delivery keeps
reader.lsrk and the refreshed codec and shape files in the standalone
manifest. Append the GDSeq projection and fixed.lsrk once, as before.
The new gc_delivery_loan calls gc_section_capacity from the base.
No change to types.lsrk is requested.

Typed value calls take caps after payload, as LE32 words in declaration
preorder for each Str or Seq, including u32::MAX for uncapped fields.
An empty slice selects wire defaults. The schema loan uses eight u64
words per node. Its parent links now support deep typed values. Use
gc_delivery_row only with admitted records and offsets.

## Audit handoff at aa1a78cb3

R6 requires a single CSV row per Rust file. Keep the six authoritative
rows under delivery, as oracle/ledger.py requires. The aggregate reads
PLAN.md independently. Please rename the checked-in root aggregate
to aggregate.csv or publish it only under the build directory. Leave
only the lead's own rows in the root coverage.csv. The generated
inventory must reflect the partial rung 2 outbox and include
delivery/loan.lsrk in the LZ row. Only the lead may change that file.

Delivery replaces the shared oracle/adapter/lz.rs in the disposable
Rust tree with [this adapter](oracle/adapter/lz.rs). Please apply the
same change in the lead's joined build. For a base-only build, move
the [loan function](loan.lsrk) into base and remove the Delivery
entry in coordination with this group. On a decode loan under 1 MiB
or exactly 1 MiB, gc_section_append still checks the complete input.
Only GC_BLOCK_FULL calls for another allocation. MIN_BYTES is 512.

The prior Tree and Pose mismatch was fixed upstream.
