# exact-windows

## Interface and ownership

| Rust item | K counterpart | Owner |
|---|---|---|
| Frame, Held, Host reexports | opaque display payloads | exact-linux owns pixels, modifier flags, session and outstanding revisions. The adapter lends observations to K. |
| Input | win_dispatch input tag and payload | Caller lends one event through completion. Size=1, Down=2, Up=3, Cancel=4, Wheel=5, Stroke=6, Expose=7, Tick=8, Close=9. |
| dispatch | win_dispatch | K issues the next request, checks dimensions, stale state, stroke outcome, editable flags and presentation result. Only successful presentation authorizes acknowledgement. The caller drops unpublished frames and propagates the original host error. |
| binary main | win_start | K chooses platform and argument policy, sequences read, decode and run, and formats failures. Host owns OS paths, I/O, plan decode and launch. |
| win32::run, window, pump | win_window, win_unwind, win_fault | K orders setup, dispatch, shutdown and cleanup, gives worker errors priority and writes diagnostics. Rust calls OLE, User32, thread and channel APIs. |
| procedure, handle | win_event | K interprets messages and modifier replies, selects static key names, decodes coordinates, computes wheel deltas and requests posts or default handling. Rust supplies the system ABI, sender lifetime and native pointers. |
| engine | win_engine, win_time, win_wait, win_frame | K chooses Tick, wait, wake and exit, computes time intervals and controls one frame in flight. Rust lends the clock and carries display objects through blocking calls. |
| present | win_paint, win_fault | K sets the top-down bitmap format, sequences DC acquisition, presentation and release and decides whether failure is visible. Rust calls GDI and reads OS errors. |

The workspace has no dependent crate. Keep the unmodified window tests as the integration boundary.

## Reproduction

Use Rust 1.100.1, RUST_TREE at EXACT3_PIN and LASER at LASER_PIN
(or K_PIN). With LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR set, run `./check.sh` or `./check.sh bench`. The driver
copies the reference into scratch, runs the recording tests, builds the
joined K, runs the three test arms and Wasm, seeds mutations, then replaces
the three sources in the copy and runs the integration checks.
The harness is 1,605 lines and the adapter 620 lines, excluding generated bindings, the public Rust enum and test data.

Host operations 1 through 6 correspond to input tags. Replies 10 and 11
finish or exit. Request 12 replays the last frame. Requests 13 through 16
stage, fetch a control, show and acknowledge. Refusals 17 and 18 return
the text services diagnostic or the original host error. Discard local
state on a trap. K takes no ownership of host resources across calls.

The startup oracle runs the actual non-Windows refusal. In a separate scratch
example it selects the Windows main body and replaces only the Win32
module with a controllable run result. It uses real file I/O, a plan
compiled from tally.contract and the exact-plan decoder. The adapter runs
the same seven cases. K checks the argument count and the completion of
each request. For errors win_problem combines the host's Debug path and
error text. The caller drops bytes and plans on every exit. The harness
compares the observed messages with oracle/startup.json. An exit code of 1
is expected for refusals and for each negative mutation run.

## Native boundary

Each callback borrows ten words on its own stack. The eight window words
record the first failure and creation parameters until cleanup. Each
present request borrows five DIB fields. K never retains pointers.
The system procedure clones the sender before any reentrant call and
keeps its address valid through DestroyWindow. The OS owns the thread
and window handles. The host also supplies the channels, native error
description, clock, plan and display resources. K returns ranges in
WIN_KEYS. The build copies that literal unchanged for the static str
borrow required by Input::Stroke. No key lookup runs in Rust.

The platform example compiles a copy of the pinned win32.rs and the
installed adapter with the real windows-sys declarations. Scripted
imports record calls, arguments, resulting input events, results and
errors. This works on Linux without a Windows desktop. Both versions use
the same Rust dispatch for this isolated comparison. The four original
integration tests separately run against K dispatch. The platform check
compares 78 callback vectors, 15 presentation and lifecycle scenarios
and a million seeded messages with a million clock input pairs. NaNs compare by class and all other floats by bits, including signed zeros. The
clock oracle uses the two expressions from the pinned file so arbitrary
bit patterns need no conversion to Duration. Every generated binding
under test must return successfully. A control that uses the original
Rust twice must agree on every fixed case and fail the return check.
This does not exercise a live Win32 session.

The platform example builds the rectangle probe twice, setting Rust
overflow checks explicitly and debug assertions to the opposite value.
The build supplies the same overflow setting to the native procedure in
overflow.rs. K requests a quit on checked subtraction overflow. With
checks off it supplies wrapping dimensions. Both paths use the same K.

Each challenged binding first returns successfully. A test-only change
to its answer must cause the predicted public effect. Returning stock
after that call must fail. Full output for the two platform processes
is saved in platform-stock.log and platform-adapter.log under the
check directory. Only exit 1 is an expected rejection of stock.

## Rebuilding and outputs

Run `./check.sh k-only` with RUST_TREE unset to build both the native
static library and the Wasm module directly from the committed K.
A full run writes `$CARGO_TARGET_DIR/windows-check/evidence.json`.
Benchmark samples go to bench.txt in the same scratch directory.
The tracked evidence.json and oracle/bench.txt are snapshots of a
completed run. Checks leave the source checkout unchanged. The
benchmark measures the benchmark child's peak RSS using getrusage
and converts macOS bytes to KiB. Linux already reports KiB.

## Mutation audit

From the crate directory, run the following for dispatch.lsrk and
main.lsrk after setting the same environment as for check.sh.

    kmutate dispatch.lsrk --root . --run 'python3 oracle/recheck.py' --out "$TMPDIR/dispatch.tsv"
    kmutate main.lsrk --root . --run 'python3 oracle/recheck.py' --out "$TMPDIR/main.tsv"

Each copy assembles the K implementation and reads the committed traces. The
first run missed a short copy and eight message cases. The final runs
reject all 80 sampled changes. The extra private checks cover capacities
on both sides of the boundary, unrecognized codes and the editable
diagnostic. Neither generated bindings nor a live display are needed
for the replay. See oracle/km/update5 for the original raw samples.

The new window procedure, pump and engine have their own replay.

    kmutate win32.lsrk --root . --max 40 --jobs 1 --fast 'python3 oracle/recheck.py win32' --run 'python3 oracle/recheck.py' --out "$TMPDIR/win32.tsv"

The current sample and SHA-256 manifest are in oracle/km/audit7.
The older 160-edit sample in oracle/km/update7 predates the DPI change.
The compiler pin, inputs and new sample are checked on each full run.

The runner compares the passing test names from the original and
adapted crates. In a separate negative run the scratch adapter returns
early from dispatch and its message formatter, the startup path for
missing arguments and the path-specific diagnostic. The original
integration tests must report failures and the startup transcripts
must differ at precisely the expected positions. The check restores
the adapter before measuring the benchmark.

The audit probes also trace successful calls in a temporary copy of the
compiler-generated bindings. The original Rust tests have no such calls.
The adapted tests must observe the K dispatch, coordinate conversion and
refusal formatting they exercise. Startup checks the return sequence of
each individual process. See AUDIT-RESPONSE.md for the signed coordinates
and Expose cases and the two distinct controls.

The compiler's version 2 test report must list the selected file as
complete. The checker verifies its path and status totals before
replacing the scratch prefix with `$TMPDIR` in the evidence. Unchanged
mutation samples retain their original pin in oracle/km/update5/compiler.txt.
