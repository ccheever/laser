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
