## For the lead

Media uses the published node membership interface in all three
writers. The manifest imports `shared/nodes_api.lsrk`, which imports
`AhNodeSet` from `shared/nodes.lsrk`. Keep the separate Session banks
for live_vectors, live_transforms and live_videos. Each writer now
passes the same ordered IDs from `ah_live_index` to `ah_live_publish`
with K's marks, even after a zero-byte encode. No membership API is
missing. All three rows were already complete at rung 2. The new
per-writer results are under `influence.membership` in the receipt.

The frozen declarations suffice. Keep the existing join order. The
six fields after the transform node carry translation and angle bits
in Rust wire order, even though the frozen names look like an affine
matrix. No shared layout change requested.

The pin has no Cargo dependent of exact-android. The evidence records the
unmodified crate suite separately from the missing dependent gate.

The href entry now takes a fresh six-word u64 bank for each synchronous
press. Use the same session, revision ticket, node and generation on
every reply. Start at op zero. A reply to sync (1), the epoch pair (2),
dialog eligibility (3), live lookup (4) or fallback press (5) advances
the bank. A result of 6 transfers the engine string exactly once. Zero
ends without a URL. Seven refuses a stale completion without advancing.
Eight requests a larger bank. Drop the bank on return. No pending loan
survives the call. The adapter only drives the operations and lends raw
epoch values, including the snapshot epoch after synchronization.

Use ah_media_reserve for decoded words (1), traversal scratch (2),
tail bytes (3) and symbol loans (4). A zero result refuses growth. A
short draft has not changed the live set.

The five assigned integration targets contain 21 distinct cases. The
local ledger records four complete sources and five replayed targets
at rung 2. Keep the paired and supplemental observations separate.
The three cases without a direct runtime call are the image source
test, core-plan admission and the non-video plan and host checks.
All three have K query replay. No Android device execution is claimed.
Media's own release still needs only the providers in join.txt. The
additional paired suite uses the landed delta and session adapters.

For large byte inputs use ah_media_window with a zeroed six-word u64
bank. Tags 1 through 3 are EXVD, EXVC and EXTF. Tag 4 projects a
UTF-8 icon for ah_symbols_encode_symbol. Re-lend up to 16 KiB at the
returned byte offset in bank[0]. Allow at least 28 input bytes unless
at the end and eight output words. Keep the whole draft private until
bank[1] is 6. Discard it on SC_NONE. For tails replace draft word 2
with bank[5] on completion. Each video row appends a sixth word for
the high half of the source offset. This leaves AhVideoTailRow and
the single-loan reader unchanged. There is no shared type request.

The schema and SVG providers still accept contiguous viewBox, path
and segment loans. For unbounded effective artwork we need a resumable
provider carrying its lexer and drawing cursor across chunks. The new
entry already handles wide SF names and trailing SVG assets.
