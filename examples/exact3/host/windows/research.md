# Portable dispatch

The first comparison records callback count and terminal result for the real
window tests, a failed replay, a failed stage followed by retry and seeded
pointer traffic. The adapter must keep Frame, Held and Host in exact-linux.
The dispatcher needs an editable bit from exact-scene (2 at this pin).
No available K scene API can read the live Linux host. The private checks
use a staged control flag and a stale observation to replay decisions.
Only integration can verify the full frame and control effects.

Baseline workload chosen before measurement is a clean Tick on a booted
and already presented tally, counting successful returns and alternating
the order of equal sized batches. Include call cost and record process RSS.

All 53 dispatch traces, seven startup traces and two private protocol
checks passed on all three K arms and Node. Fourteen mutations failed.
The four original tests link against generated bindings. The adapter
retains the Rust enum and holds the pending Painted value and control
iterator position between requests. The original host owns frame
allocation and callbacks. K has scalar state only. A stroke leaving the
window and two revisions back to back have synthetic protocol coverage.

The process comparison adds missing and excess arguments, read and
decode errors, launch success and launch refusal, and the Linux stub.
Host paths and I/O errors are Linux observations. The launch responses
are simulated. No Win32 library, callback, timer or paint behavior was
tested. There is no dependent for rung 3. No available exact-linux K
provider or K plan decoder accepts this live host or decoded Plan.
The K programs do not inspect their layouts. The editable constant
is checked against the Rust provider during integration. There are no
shared K records here for the native record import update.

The earlier eight 200,000-call batches took 2.08–3.61 ms in K
including adapter versus 0.80–1.03 ms in Rust. Both use the same test
process and host, with opt-level 3 on exact-windows and release K.
Peak RSS was 44,452 KiB for the combined process. This does not isolate
memory by arm or measure painting. Keep the shipping Rust.

## Compiler update 2

The joined declaration scan found no collisions, and the compiler
accepted all call sites. There is no eq_at, i64 slice, arena, f32
literal arithmetic or large local buffer here. The largest fixed local
in a replay is 512 bytes. The compiler pin exported by the run environment
and the version printed by rustc now enter evidence at run time.

The first independent sample refused 39/40 dispatch and 32/40 startup
changes. Missing cases were short storage, unknown diagnostics, the
text services message and the exact message buffer allowance. The
private tests now pin those contracts. Repeating the same samples
refused 40/40 in both files. The process-level tests retain the seven
reference results and the simulated window completion described above.

The negative probe in repro/window_callback.lsrk is separate from the
build. A procedure name cannot be passed as a system callback address.
Requests can delegate this operation to a real Windows host. Registering
and owning that callback, window handles, threads, and pixel presentation
is the platform interface left in win32.rs. A workspace search at the
pin still finds no Cargo dependent of exact-windows.

The refreshed check compares the actual passing test names from
both Cargo runs. All four passed with K and all four failed when
dispatch returned early. Separate early returns changed startup
cases 0 through 4, covering Linux, missing and extra arguments and
the two path diagnostics. The two simulated launches stayed the
same. All 64 checks passed per arm and under Node. Lean approved
12 sites with 7 residual and the 14 deliberate edits all failed.

The updated oracle/bench.txt contains eight alternating optimized
Tick batches, each 200,000 calls. K including bindings took 11.35–19.46 ms,
Rust 0.94–7.06 ms, and process high-water RSS was 44,900 KiB. These
are elapsed times on a heavily shared Linux host. The K batches are
slower and the change in machine load makes comparisons between
runs unreliable. The sample does not include Win32 presentation.

## Compiler update 3

The archive run on Linux x86-64 used compiler 2f0700f0 and Rust
1.100.1. All 65 tests passed per arm and under Node. These include
a fifth private test combining a host error with a leave request or
an editable control and checking argument versus platform precedence.
The process adapter uses a checked argument count. Dispatch continues
to pass signed coordinates as the same 32 bits. All four original
integration cases and seven process cases agreed. The 14 seeded
changes, the early-return checks and both 40-edit kmutate samples
were refused. Lean approved 12 sites with seven residual checks.

The static library and Wasm module also built without RUST_TREE.
An extra development Wasm trace reached all seven implementation
functions. The non-Windows process refusal and simulated launches
do not establish Win32 parity. Update 3 still rejects the function
value in repro/window_callback.lsrk. No real dependent was found.

The latest eight paired Tick batches in oracle/bench.txt took
10.78–22.05 ms in K with bindings and 0.92–11.63 ms in Rust. Peak
child RSS was 43,008 KiB. Timings are noisy on this host. The median
K batch remains slower. The memory measurement now uses getrusage
for the test process and the executable comes from Cargo JSON.
The macOS path is untested here.

## Update 5 and both reviews

The stock display fixture acquires a visible frame when it becomes
clean. The new private test supplies clean and invisible directly to
the state machine, then checks the other three combinations. The
additional signed-pointer Rust harvest records all eight Down and
Cancel events, including x = -1. The original signed conversion passes.
Reinterpreting that argument as unsigned yields a different f32.

The runtime check now records the successful generated binding returns
in each test and startup process. The stock run gets the same public
answers while producing no markers. Both original negative controls
also ran. All four tests failed on early return and the expected five
startup messages changed. Each of the 16 explicit K edits was refused,
as were the 80 kmutate samples. All 74 tests passed on native optimized,
sanitized, Pilot and Wasm builds. Lean approved 12 of 19 sites. No
residual guard was removed. The separate development Wasm probe
observed all seven implementation functions.

The eight paired batches took 3.85–8.45 ms in K and 1.04–4.32 ms in
Rust. Peak child RSS was 43,776 KiB on Linux. See oracle/bench.txt for
the raw samples. Host contention makes timing variable. The native
Windows API and macOS execution remain untested.

## Compiler Update 7 and the Windows platform file

The unchanged baseline on 3214567e passed 74 tests per arm including
Wasm with 12 of 19 Lean sites approved. Both portable K files and their
original vectors and test bodies are unchanged. The two 40-edit samples
remain pinned to 91ed8193.

The native procedure address in repro/window_callback.lsrk still produces
LSR0102 at line 8. The Windows ABI requires a system procedure that
remains callable across threads of execution and nested native calls.
An explicit callback stack loan removes that requirement from K. Each
native operation returns observations to the K transition that requested
it. The pinned Windows source and the adapter link to the same scripted
imports in one example. The example uses native threads, real channels,
the original plan decoder and display. Its test hooks only expose the
private entry points. The clock hooks use the arithmetic expressions
from the pinned source with the observed seconds and timestamps as
arguments. This permits NaNs and infinities without constructing invalid
Durations. The shared key name literal has static storage on the Rust
side because Input::Stroke requires a static reference. K chooses its
byte range for each event.

The first paint probe reused the previous run's injected GetDC failure.
Resetting the fake before each independent run removed that interference.
The bit comparison then found a real mismatch. At (-0.0, +0.0) Rust
returned bits 0 for the delay and K returned 9223372036854775808.
Clamping all nonpositive and unordered delays fixes this. The case now
runs in every replay and changing the guard back fails the check.

At the same compiler pin the extended implementation passed 157 tests
per arm on optimized native, sanitizer, Pilot and Wasm. Lean approved
83 of 98 sites, with 15 checks retained. A development Wasm trace
entered all 20 implementation functions. The added cases comprise
78 callback vectors and five tests of lifecycle, presentation, engine,
channel and diagnostic contracts. A million seeded messages compared
input payloads, native call order and return values. Clock and wait
results matched by raw bits on the nine-by-nine boundary grid and the
million generated pairs. All 14 fixed presentation and lifecycle
scenarios agreed. Running the stock procedure, pump and presenter twice
produced the right answers and was rejected for missing K returns.
The final tests observed all nine new bindings. The 28 explicit faults
and 160 sampled win32.lsrk edits were rejected without timeouts.

All four original integration tests passed through K and the seven
startup transcripts matched. No Cargo dependent exists for rung 3.
No live Windows or macOS run was available. Eight 200,000-call Tick
batches took 3.23–3.41 ms in K including bindings and 0.91–1.10 ms
in Rust. Peak child RSS was 43,008 KiB. These timings measure clean
dispatch on shared Linux hardware and exclude the Win32 calls.

## Reply controls and DPI boundaries

At the compiler pin 3214567e the extended replay passed 159 cases
per arm and in Wasm. Lean approved 90 of 105 sites with 15 residual.
The 30 explicit mutations and 40 new sampled faults were refused.
All 78 callback cases and 15 platform scenarios, four rectangles per
overflow setting, a million generated callbacks and clock pairs,
seven startup paths and four original tests passed. NaNs compare by
class and other floating results by bits. See AUDIT-RESPONSE.md for
the separate negative controls. Eight alternating clean Tick batches
took 3.40–8.10 ms in K including bindings and 1.01–3.03 ms in Rust.
Peak child RSS was 43,776 KiB on the shared Linux host.
