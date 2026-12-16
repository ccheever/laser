# Streaming music in K

The joined library exports a block, queue and playback interface.
All function names in the table carry the prefix `game_music_`. Joined K
sources share private records. Callers supply samples, track bytes and
commands. Rust is used by the reference and the compatibility adapter.

| Rust public API | K counterpart | Authority |
|---|---|---|
| BLOCK_FRAMES, EXM1_HEADER_BYTES | literal bounds in track and parse | K constants, 1024 and 40 |
| TrackMeta (channels, sample_rate, loop_start_frame, loop_end_frame, frames_per_bar), Exm1Header (plus total_frames, block_count) | MusicHeader (channels, rate, start, end, bar, total, blocks), meta | K validates before use |
| BlockError | status and offending header, index or step byte | K identifies truncated, magic, channels, rate, bar, loop, range, capacity and corrupt predictor errors |
| Exm1Header::block_bytes, block_slice, valid_frames | stride, block, valid | checked interval into borrowed blob |
| encode_exm1, parse_exm1_header, decode_exm1_block | plan, track, encode, parse, decode | K owns encoding, padding, state carry, sizing and publication |
| StreamQueue::new, MAX_BUFFERED_BLOCKS | new, capacity, session | K allocates ring and stereo storage, 1 to 94 slots |
| header, generation, cursor_frame, buffered_blocks, capacity_blocks, credits_available, underrun_frames | MusicHeader and MusicQueue fields, capacity minus used | queue owns counters and tags |
| seek, with_stale_generation_fault, push_block, feed_from_blob, next_block_to_fetch, render_add | seek, stale_fault, push, fetch, feed, next, render_wide | decode before commit, stale input spends no credit, seek retires all slots |
| Transition::{Now,NextBar,LoopEnd}, MusicCommand::{Play,Stop} | 0,1,2 and MusicCommand | caller submits track, gain, fade and transition or stop |
| MusicScheduler::new, MAX_LAYERS, active_layers, transitions_fired, rendered_frames | MusicScheduler, session, count, fired, now | scheduler owns four slots and clock |
| schedule, feed_all, feed_with, render_tick | schedule, refill, render_tick, part | scheduler replaces pending play, drops quietest layer, retires silent layers and feeds from borrowed tracks |
| tick_frame_count, mix_pre_clamp | checked_tick, common, mix | K computes exact rational interval and single clamp |

The K session owns four stereo rings and their tag storage. The caller
lends a track bank, a sequence of 32-byte instructions and output space.
A failed render preserves the number of published frames. Only that prefix
is committed. The caller can retry the script with larger storage. The
owned encoder allocates its result in a K Arena. Its caller drops
that arena. The portable encoder accepts a byte destination and reports
insufficient space before writing.

The adapter translates types and errors, invokes callbacks and materializes
Rust Vec results and persistent queue buffers. K chooses the next action,
layer, slot and frame count. Both native and Wasm exercise arena allocation,
refusal and retry.

Track IDs and render counts are u64. In the compact session, bytes 4–7
and 28–31 hold the low and high halves of the track ID. Both clocks and
public header positions use u64. Block selection takes the low 32 bits of
the frame number divided by 1024. Incrementing the last queued block at
u32::MAX still fails with checked arithmetic. An empty ring can advance
without any output loan. Each ABI slice has a u32 length. The adapter
passes full track lengths and offsets as u64 values, streams one block
per call and splits long output across even sample windows. It commits
fade progress only at the end of the original scheduler span. A second
integration run lowers the loan size to 254 samples.

With the same environment, `bash check.sh bench` alternates one million
tick intervals at 44100 Hz and 120 ticks per second in each implementation.
See research.md for the single run.

Run `bash check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR,
LASER_CACHE_DIR and RUST_TREE set. RUST_TREE names the checkout above
game. Use Rust 1.100.1 and set K_PIN or LASER_PIN to the full compiler commit.
`bash check.sh k-only` builds the static K library without RUST_TREE or
any Rust source. The launcher locates clang before adding the shim to
PATH. On Darwin it drops the lld option for SDK compatibility. Linux
keeps it. The Wasm build enables bulk memory for overlap-safe copies.
It retains sanitizer and optimization flags. The new compiler accepts the system archiver.

The full run writes logs, generated modules and evidence.json under
`$CARGO_TARGET_DIR/music-run`. The checkout stays unchanged. The evidence
records the active compiler revision and the output of `rustc --version`.
Cargo reports dependency artifacts in its JSON build output. Comparisons
accept any NaN for an expected NaN and preserve the sign of zero.

After a successful check, `python3 oracle/sweep.py track exm1` reproduces
the round-three sample. Use only changed file stems for later work.
The fast stage runs committed K vectors first with at most two jobs and
40 edits per file. The full check verifies the SHA-256 manifest and
recorded results in `oracle/sweeps`. See `AUDIT-RESPONSE.md` for what
the individual controls establish.

Only a normally passing test with a corresponding failure at a disabled
binding contributes to the integration count. The evidence reports all
Cargo passes separately.

The generated queue uses a u64 failure offset for multi-chunk renders.
Rebuild callers with the current bindings. The native slice ABI still
uses u32 lengths. The edge driver compares the stock and integrated
transcripts in the target directory before recording their length.

Coverage excludes 401 adapter lines including any patch context and
2,312 other lines in `oracle/`, including drivers, tests and recorded sweeps.
