# exact-windows

## Interface and ownership

| Rust item | K counterpart | Owner |
|---|---|---|
| Frame, Held, Host reexports | opaque display payloads | exact-linux owns pixels, modifier flags, session and outstanding revisions. The adapter lends observations to K. |
| Input | win_dispatch input tag and payload | Caller lends one event through completion. Size=1, Down=2, Up=3, Cancel=4, Wheel=5, Stroke=6, Expose=7, Tick=8, Close=9. |
| dispatch | win_dispatch | K issues the next request, checks dimensions, stale state, stroke outcome, editable flags and presentation result. Only successful presentation authorizes acknowledgement. The caller drops unpublished frames and propagates the original host error. |
| binary main | win_start | K chooses platform and argument policy, sequences read, decode and run, and formats failures. Host owns OS paths, I/O, plan decode and launch. |
| win32::run (private module) | host only | Win32 owns OLE, windows, callbacks, message pump, channels, threads, deadlines and GDI. |

The workspace has no dependent crate. Keep the unmodified window tests as the integration boundary.

## Reproduction

Use Rust 1.100.1, RUST_TREE at EXACT3_PIN and LASER at LASER_PIN
(or K_PIN). With LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR set, run `./check.sh` or `./check.sh bench`. The driver
copies the reference into scratch, runs the recording tests, builds the
joined K, runs the three test arms and Wasm, seeds mutations, then replaces
dispatch in the copy and runs Cargo. The harness is 520 lines and the adapter
158 lines, excluding generated bindings, the public Rust enum and test data.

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

Each copy assembles both K files and reads the committed traces. The
first run missed a short copy and eight message cases. The final runs
reject all 80 sampled changes. The extra private checks cover capacities
on both sides of the boundary, unrecognized codes and the editable
diagnostic. Neither generated bindings nor a live display are needed
for the replay. See oracle/km/update5 for the latest raw samples.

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
