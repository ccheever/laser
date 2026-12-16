# Vulkan readings

K schedules launches, adapter probes, matched quads, CPU sets and debug
counts. It controls cache access, releases and publication. Real device
execution remains blocked. The admission tests can use the published K
measurements judge independently of a Vulkan driver.

Use the pinned LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
K_PIN, EXACT3_PIN and RUSTUP_TOOLCHAIN environment. For comparisons, set
RUST_TREE to the pinned checkout. Run these commands from this directory.

- `./check.sh build` builds the joined native64 and wasm32 graphs with
  Lean without Rust sources.
- `./check.sh` rebuilds the reference and compares committed vectors,
  executes the Unix and admission overlays and writes
  `$CARGO_TARGET_DIR/vulkan_readings/evidence.json`. The checked-in
  evidence is a snapshot. This command leaves the checkout unchanged.
  The runner reuses matching sweeps with their original compiler pins.
  `./check.sh test` omits sweeps and leaves evidence unchanged.
- `./check.sh bench` prints nine pairs and writes bench.csv in the
  vulkan_readings build directory under CARGO_TARGET_DIR.

The group owns 678 production K lines. Scaffolding includes 1,448 Rust
oracle and benchmark lines including reading.in, 127 adapter lines
including stat.in, 800 Python lines and 649 K test lines. The measurements
dependency adds 328 Rust adapter lines and a 289-line input generator.
Counts exclude the lead's runner, generated bindings and reference sources.

## Interface and ownership

The ledger distinguishes plans from measured behavior. All calls borrow
their input. The invoking process reserves the output loans. K alone
advances the continuation, publishes the result or schedules cleanup.
A completion belongs to one generation and ticket. On a trap discard
unpublished data and treat its cost as unknown.

| Rust item | K entry or oracle role | Owner |
|---|---|---|
| matched_vulkan::main | gv_readings_quad, gv_reading_step in matched mode | K orders device creation, manifest registration, quad check and release. Host supplies the directory argument, bytes and device effects. |
| reading::main | gv_readings_entry | K selects platform dispatch. Host provides the target. |
| reading::run | gv_reading_step, gv_readings_attempt, gv_readings_filter, gv_readings_frames, gv_readings_spans, gv_readings_thermal | K schedules qualified work, reads observations and selects exit codes. Host lends device and clock handles. |
| ffi::thread_cpu_ns, counter, warm | host completions | Platform clock, perf and Vulkan calls. Cache provenance must be established before warm open. |
| private::directory, saved | gv_readings_cache, gv_readings_directory | K owns open order, descriptor handoff and refusal. The Unix host holds descriptors during calls. |
| admission::frame_cell and frame_bar_tests | measurements gm_admit, gm_work, gm_verdict | Rust retains the test inputs and checks. Measurements owns evidence and verdicts. |
| launch_table_tests | gv_processor_spread | K replays all median batches. Rust reconstructs tables and checks the README. |
| laps::{STRIDE,Phase,PHASES,Call,CALLS,Fault,cpu_ns,Sums,Laps,Native} | Rust corpus instrumentation | Rust owns clock reads, counters, lap markers and guard drop. |
| probe, probe_frame::ffi::thread_cpu_ns, probe_models | Rust corpus tests | The corpus owns fixtures and device traces. |
| probe_pipeline::{words,afresh,GroupLayout::flagged} | Rust model injection | The corpus owns shader and layout trials. |
| probe_threads::{setting,opening,warm,submitted,warmed,print} | Rust corpus probes | The test harness owns thread placement observations. |

The timing workload is repeated conversion of the same three launch
spans. Compare optimized elapsed nanoseconds in alternating order, verify
a checksum and collect process peak RSS. No shipping performance claim.

### Cache protocol

gv_readings_cache takes a zeroed 18-word u64 loan per invocation. Words
0 through 5 are generation, ticket, opcode, target, flag bits and mode.
6 is the terminal reason. 7 selects make, reopen, read or write from zero.
The caller sets the directory token in 3 for openat. 8 through 13 are
reply generation, ticket, status (0 OK, 2 EEXIST, 1 other), descriptor
or uid, st_mode and effective uid. 14 cancels after the pending effect.
15 counts the borrowed path pages at offset zero. Each is at most
UINT32_MAX bytes. The syscall takes the contiguous OS path.
K retains the borrowed or opened directory in word 16 and the opened
file in 17. Word 3 names the current target, including on transfer or
close. The opcode determines ownership even when the token is zero.
The shared table resolves a reply by ticket before changing either token.

3584 through 3589 request mkdir, open, fstat, relative read open, relative
write open and close. 3590 is terminal. Return 1 requests an effect, 0
transfers word 3, 2 refuses, 3 needs space and 4 rejects a stale call.
gv_readings_message takes validated UTF-8. Reason 0 returns the directory
name, 1 through 6 format errors, and 7 denotes cancellation. Discard the
output on UINT32_MAX. The Unix adapter lends
one-byte references 0 and 1 for the OS-rendered path and errno. It copies
the referenced strings once at the positions returned by K. The direct
ABI comparison also runs with the full strings.

### Launch protocol

gv_readings_entry selects Linux (1) or Android (2). gv_reading_step
takes a zeroed 20-word loan. Set 0 to a fresh generation, 3 to mode
(cold, warm, wgpu, adapter, wgpu-adapter or matched, from zero), 4 to
process 0 through 2. Request ticket and op are 1 and 2. Mode and process
identify the target. Word 5 holds the exit code and 6 the outstanding
file, device, directory and adapter bits. Pass generation, ticket, error
flag, observation and cancellation in 7 through 11. K retains the
committed and retried flags in 12 and 13. Return the descriptor token
in word 10 on successful directory and file opens. K retains directory
and file in 14 and 15, and clears them on close. Words 16 through 18
hold the initial private open operation, flags and mode. Word 19 names
the target of the file or close request. gv_readings_cache_name writes
the 11 bytes of cold0.cache through cold2.cache for processes 0 through 2.
Status codes match cache.
A failed effect or cancellation unwinds outstanding ownership. Publish
a launch or adapter row only on request 3646.

| Operation minus 3616 | Effect in order |
|---|---|
| 1–7 | temperature, manifest read, manifest validation, directory, open saved, read envelope, close file |
| 8–11 | decode manifest, read frame, load (f64 bits), sleep 300 seconds |
| 12–16 | native, trusted warm, wgpu, register, first submission |
| 17–21 | loaded flag, unread flag, save, open replacement, write envelope |
| 23–27 | drop device, close directory, select adapter, drop adapter, find wgpu adapter |
| 28–31 | check quad, read quad, emit row, terminal |

For a test compiler only, gv_readings_turns accepts five words per
attempt in one batch. Supply batch, ticket, turn (free, first, second)
and expired flag. Read the fifth word for wait (0), return (1), return
and release (2), or timeout (3). Only a waiting ticket may retry with
the same turn. A malformed trace returns 4, a short row 3, a timeout 2.
The caller discards the incomplete suffix. The live submit has no turns.

### Frame sets

gv_readings_frames takes 183 zeroed u64 words. Set generation in 0,
process in 6 and set kind in 7 (free, held or sampling, from zero).
Words 1–5 carry ticket, op, executor, frame count and extra samples per
frame. Word 8 counts private blocks and 9 tracks the load retry. Reply
with generation, ticket, error or cancellation flag in 10–12 and up to
three observation words in 13–15. Exit code and published count are
16 and 17. Read the executor-major block triples from 18 and 90 only
after publication. From 162 read seven median/min/max triples, first
paired ratios then CPU, wall and off-CPU per executor. Sampling instead
publishes eight counter triples per arm and a nanosecond cost in 162.

3649 reads thermal status. 3650 reads load bits. 3651 sleeps for the
requested seconds. 3652 warms and drains, 3653 reads a drained block
and 3654 returns elapsed thread nanoseconds for the control loop.
3655 is terminal. Each block uses one submission per frame and the
processor's observer. The enclosing attempt must withhold accepted sets
until all its required sets have qualified.

### Numeric observations

gv_readings_samples consumes interned process headers and drained blocks
in one call. Each seven-word header carries the process, start and count
in the capacity table, most capable core, cycles open, instructions open
and whether the counter settings are known. Supply UINT32_MAX for an
absent core and 2^32 for an unknown capacity. Later headers replace
earlier headers for the same process.

The 13-word blocks contain process, workload, block number, frames, CPU,
wall, off-CPU, drained time, MHz, clock present, cycles present,
instructions present and observed core. Times and MHz are binary64 bits.
The result has six words per block in input order. Read the most capable
core, observed capacity, busy fraction, estimate present, cycle estimate
and drained time. K refuses mismatched counters (2), short loans (3),
unknown processes, duplicate block identities and invalid fields (4)
before writing output. Source text, topology discovery and the individual
counter triples remain with the processor provider.

### Process attempts

gv_readings_attempt uses a zeroed 20-word loan. Supply generation in 0,
mode (CPU 0 or debug counts 1) in 3, process in 4, filter in 5 and frame
count in 6. Set word 19 to 1 for checked arithmetic or 0 for wrapping.
An upload subtraction underflow in checked mode requests cleanup and
reports panic status 1 without publishing an upload count. The default
frame count is 600. Use zero for an absent filter or
gv_readings_filter for an explicit string. K owns ticket and op (1–2),
set index (7), exit and owner bits (8–9), request argument (16) and
upload observations (17–18). Reply with generation, ticket, error and
three values in 10–15. A successful hold reports zero. A timed set
reports its disposition. Counter results use all three values.

| Operation minus 3680 | Effect in order |
|---|---|
| 1–6 | native, reference, compare identity and name, register quad, setup, open observations |
| 7–11 | timed set, hold core, missing held row, sampling, release hold |
| 12–16 | accept rows, discard rows, drop reference, drop native, completion row |
| 17–22 | prime native, prime reference, reset, native blocks, read counters, native drain |
| 23–28 | upload baseline, reference blocks, uploads after, reference drain, output, terminal |

gv_readings_quad joins the raw Unix argument with the requested leaf
for ops 3618 and 3645. It returns the path length, UINT32_MAX for short
storage or invalid op, or UINT32_MAX minus one with the 17-byte missing
argument diagnostic. The K quad validator and the Vulkan queue have not
been linked to this dispatch. See research.md for the replay boundaries.
