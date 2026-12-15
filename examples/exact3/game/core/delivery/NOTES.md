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

## Second audit handoff

The aggregate ledger now leaves the six rows to Delivery. R6 is
resolved. The combined join must include cursor.lsrk after the shared
codec. Calling oracle/adapter/overlay.py also installs the opt-in
Reader transport in the scratch data crate. The public probe can run
as a standalone example with the lead's ordinary API. Only the
separate group check adds the private smoke calls temporarily.

Delivery replaces the shared oracle/adapter/lz.rs in the disposable
Rust tree with [this adapter](oracle/adapter/lz.rs). The joined build
gets that change when it calls the Delivery overlay. For a base-only build, move
the [loan function](loan.lsrk) into base and remove the Delivery
entry in coordination with this group. On a decode loan under 1 MiB
or exactly 1 MiB, gc_section_append still checks the complete input.
Only GC_BLOCK_FULL calls for another allocation. MIN_BYTES is 512.

The prior Tree and Pose mismatch was fixed upstream.
