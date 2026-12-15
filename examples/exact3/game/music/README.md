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
| encode_exm1, parse_exm1_header, decode_exm1_block | track, parse, decode | K owns encoding, padding, state carry, sizing and publication |
| StreamQueue::new, MAX_BUFFERED_BLOCKS | new, capacity, session | K allocates ring and stereo storage, 1 to 94 slots |
| header, generation, cursor_frame, buffered_blocks, capacity_blocks, credits_available, underrun_frames | MusicHeader and MusicQueue fields, capacity minus used | queue owns counters and tags |
| seek, with_stale_generation_fault, push_block, feed_from_blob, next_block_to_fetch, render_add | seek, stale_fault, push, feed, next, render | decode before commit, stale input spends no credit, seek retires all slots |
| Transition::{Now,NextBar,LoopEnd}, MusicCommand::{Play,Stop} | 0,1,2 and MusicCommand | caller submits track, gain, fade and transition or stop |
| MusicScheduler::new, MAX_LAYERS, active_layers, transitions_fired, rendered_frames | MusicScheduler, session, count, fired, now | scheduler owns four slots and clock |
| schedule, feed_all, feed_with, render_tick | schedule, refill, render_tick | scheduler replaces pending play, drops quietest layer, retires silent layers and feeds from borrowed tracks |
| tick_frame_count, mix_pre_clamp | tick, mix | K computes exact rational interval and single clamp |

The K session owns four stereo rings and their tag storage. The caller
lends a track bank, a sequence of 32-byte instructions and output space.
A failed render preserves the number of published frames. Only that prefix
is committed. The caller can retry the script with larger storage. The
native owned encoder allocates its result in a K Arena. Its caller drops
that arena. The portable encoder accepts a byte destination and reports
insufficient space before writing.

The adapter is 312 lines. It translates types and errors, invokes supplied
callbacks and materializes Rust Vec results and persistent queue buffers.
K chooses the next action, layer, slot and frame count. The harness has
770 lines including drivers, scripts, mutation data and the compiler launcher.
Neither count includes generated bindings. Portable track IDs and slice
lengths must fit in u32. The native Arena test is excluded from Wasm.

With the same environment, `bash check.sh bench` alternates one million
tick intervals at 44100 Hz and 120 ticks per second in each implementation.
See research.md for the single run.

Run `bash check.sh` with LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR,
LASER_CACHE_DIR and RUST_TREE set. RUST_TREE names the checkout above
game. Set LASER_COMPILER_PIN when running with a separate toolchain.
`bash check.sh k-only` builds the static K library without RUST_TREE or
any Rust source. The launcher locates clang before adding the shim to
PATH and drops the lld option because of the SDK's arm64e.x1 TAPI files.
It retains sanitizer and optimization flags. The new compiler accepts the system archiver.


After a successful check, run `python3 oracle/sweep.py` from this directory
for the separate kmutate sample. It tests up to three mutations per
top-level implementation file with seed 1. To select files, pass their
stems as arguments. Captures, logs and compiler output stay in the target
directory. See research.md for the sample size and interpretation.
The two unchanged behaviors in mutation-survivors.tsv still appear in kmutate output.
