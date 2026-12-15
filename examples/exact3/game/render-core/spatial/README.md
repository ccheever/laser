# Spatial culling

The six fields of RcBox3 carry binary32 values by their bits. The grid
borrows ten words per pose in the storage endpoint order. rc_grid_key
returns the Morton code and the number of radius evaluations. rc_place_cell
writes 21 words in this order.

| Words | Value |
|---|---|
| 0–3 | Code, cell presence, settle flag, radius calls |
| 4–14 | Cell limits, scale, optional axis and fixed flag |
| 15–20 | Fitted world box. rc_box_valid distinguishes absence |

rc_planes prepares six clip planes and rc_outside tests a box. A plane
uses nine u64 words for the flush flag, inward coefficients and pre-sum
magnitudes. rc_rebind reports unchanged, replacement, unsubscribe or
subscribe. The queued bit and two settle bits change via rc_pending.
rc_span_step coalesces consecutive visible bands. The host still owns
the order observer, seek, backing lists, renderer and record handles.

Run ./check.sh here for the combined suite. RC_JOIN_CHECK=1 ./check.sh
runs only this differential. ./check.sh bench measures placement.
The shared driver copies the original Rust cell and geometry modules
into a temporary harness and adds read-only field access for comparison.
The sort expression comes directly from spatial/store.rs. The Rust
oracle and field readers use 340 lines. The K replay uses 86 lines.
The Rust adapter uses 158 lines plus 48 Python setup lines. The Rust
benchmark uses 136 lines. These are all excluded from port counts.
