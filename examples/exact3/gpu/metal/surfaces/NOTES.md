# Integration

The lead's overlay loader invokes surfaces/oracle/overlay.py after native
and pacing. Run from the Metal directory. Stage all siblings listed by
join.txt and consume generated bindings only from the resulting archive.
The production overlay relies on native for Layer lifetime, pacing for the
shared update slot, and shared for layer indexing, visibility and retries.

## For the lead

No changes to frozen records requested. The parallel retain and the queue
retirement list are still shared with other groups. Keep the queue's
serial retirement in lib.rs. Transfer still reads MetalSurface.read directly,
pacing writes MetalSurface.source and MetalSurface.pacing directly, and the
executor holds ExecutorSlot across calls. A migration to K-only storage
requires their corresponding overlay edits together. In particular, a
GmSurface.read slot must store a full u64 ID including 0 and u64::MAX.
