# Seat transitions and marked pages

The original drop guard and the K completion action agree on the
commit path and rollback with and without previous seat content.
Each marked page oracle records the ordered ranges and the action
for break indices before, inside and past that page. The first
borrow check caught an attempt to read producer and record IDs in
the argument list after the edit loan started. Copying the two IDs
before the call resolves it, without duplicating any owner.

## Marked page timing

Each digest covers 16,384 pages of 512 rows with four bit patterns.
Across 21 rotating triples after three warmups, K took 33.38%
longer than the original Rust loop (bootstrap 95% interval 33.16%
to 72.55% longer). Compared with Rust producing the identical
packed buffer K took 0.31% longer (0.22% to 49.57% longer).
The original calls the consumer immediately. Both packed loops
use an additional 1,024 bytes of stack for up to 256 ranges and a
second traversal. No loop allocates heap memory. Do not adopt.
Profile dense and sparse pages separately with consumers attached.

## RFC candidate for iterator fusion

Investigate an inlinable iterator for maximal set-bit runs across
words. Require the same range order, no allocation and no escaped
page borrow. Compare a K consumer fused into the scan against the
Rust closure and the packed protocol on both targets. Astra 6.3,
Fable and Neon were left open under the lane rules.

## Sync lane baseline and marked rows

On the current pin the 21 triples in paired.csv agree on every digest.
The paired median overhead is 31.56% (95% bootstrap interval 27.88 to
36.46%) against immediate Rust consumption and -0.27% (-2.12 to 2.62%)
against the same packed buffer in Rust. The second interval crosses zero.
The page comparison measures neither the new singletons nor the callbacks.
Singletons borrow a 64-word stack buffer (256 bytes) with no heap allocation.
The Rust reference extracts the actual sparse loop and the break cursor
from renderer/world.rs. The extra 100 cases include present and absent
high bits, adjacent breaks, the final u32 boundary and restart runs.

## Session

The native owner uses the shared seat and pass contracts unchanged.
The lease packs a one-based storage index and a generation in u64.
The host keeps the RAII guard and the Seat fields borrowed by frame
and post. K allocates and reuses seat slots, rejects duplicate active
views and stale leases, and restores the last serial on unwind with
visibility off. A pixel-only seat acquires its first lease on read.
The live post and layer callbacks stay in Rust. K owns installation,
including duplicate post refusal and the sticky mip choice.

The native session has no Wasm ABI. Test the same helpers on local
arenas on Wasm, Pilot and both native arms. The linked Rust overlay
exercises the persistent generated API. The producer's callback can
panic while the Rust guard holds a K lease. No K call is active then.
