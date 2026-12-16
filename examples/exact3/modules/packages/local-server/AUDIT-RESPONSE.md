# Local server audit response

## Follow-up on the two source rows

The current [evidence](evidence.json) adds generated JNI and readiness
comparisons and a replay of each decision in the FFI and wake matrices.
Both rows now have rung 3 evidence. The earlier downgrade is recorded below.

[The generator](oracle/branches.py) checks the set of direct K bindings
against the adapters. Only the disposable control binary changes the
returned scalar or a published record word. It calls the real binding
first. [The runner](oracle/branches.rs) records an unmodified trace, then
changes one result per run. Each run must reach the identical prefix
and fail its case. The committed [FFI](oracle/ffi_branches.json) and
[wake](oracle/wake_branches.json) lists independently constrain the
order and count. A disappearing call invalidates the list.

The four tests refused 108 FFI decisions plus 16 injected completions,
and 73 wake decisions plus 48 setup failure decisions. The independent
47 controls still cover the indirect lookup. Original integration runs
use the real ABI. The disposable control binary uses Rust calling
conventions where caught panics would otherwise cross a C boundary,
and guards against an invalid injected drop. Shortcuts on inputs outside
the recorded cases can still escape these finite tests. The live platform
was macOS arm64. The third review predates these changes.

### Two additional adapter substitutions

In a disposable copy I kept the K calls but returned BindFailed directly
for a destroyed session and computed the half-close sequence in Rust.
The 47 earlier checks still passed. The new checks failed both tests,
with the following diagnostics.

    failed_bind ignored decision 4: ls_publish:false,false
    half ignored decision 1: ls_signal:0,false

The scratch runner continued after the first rejected case to record
both failures. The committed check fails immediately.

## Earlier review

The third review tested b32b33794 on Linux x86-64. The reviewer
reported no differences across 2,000,214 additional Rust comparisons.
The integration accepted three Rust substitutions. I lowered ffi.rs
and wake.rs to **partial, rung 2** in [coverage.csv](coverage.csv).
At that revision all five source rows had that status. The five test files retain
rung 3 replay. The extra controls below cover the reported branches.
They do not generate a Rust replacement at every adapter branch.

## F1. Rust substitutions A5, A6 and A7

The earlier 26 controls could all fire even if Rust made these decisions.
I added 21 independent changes to the results of completed K calls.
Each must break a specific test that passes without that change.
The original test suites and the adapter under test are unchanged.
The fault selectors are in [controls.py](oracle/controls.py).

| Substitution | New checks | What the test observes |
|---|---|---|
| A5. Decide bind refusals in Rust | Eight ls_ffi changes, limited to null handle, null record, each side of the host and port ranges, invalid C host and invalid JNI host | [bind_refusals](oracle/ffi_controls.rs) checks C status and signed JNI return. A successful bind cannot trigger these faults. |
| A6. Compute TCP transitions in Rust | Nine phase changes plus wrong handling of a mismatched peer and an injected bind error | [Two TCP tests](oracle/wake_controls.rs) check endpoint identity, TCP_NODELAY, nonblocking setup and propagation of AddrInUse. |
| A7. Handle Unix poll failures in Rust | Separate ls_poll changes for EINTR and EBADF | [poll_retries_only_interruption](oracle/wake_controls.rs) expects the pending wake after EINTR and the original error after EBADF. |

In the disposable test binary, the first accept can return a stream
from a different loopback listener. The intended connection is still
in the backlog. The poll wrapper can supply one failed call and its
error before forwarding subsequent polls to the OS. A wake is already
pending, so an incorrect retry of EBADF returns a visible wrong result.

I applied the three substitutions together to a scratch copy. The
focused result-control stage exited 1 with `wrong K answers ignored`.
It listed all eight FFI, eleven TCP and two poll changes. The earlier
26 controls still rejected their faults. This was a focused check
on update 6. The clean update 7 run uses the unchanged adapter.
A8 remains covered by the existing per-operation wake argument trace.

## F2. Swift dependent test

[swift.py](oracle/swift.py) prints SKIP with the test name and reason
off macOS and records both in `dependent_hourly`. I exercised that
branch with a simulated Linux platform value. On macOS, missing xcrun
fails the check. The runner requires the named Swift case to pass using
the integrated auth-session test binary. The Linux reviewer could not
run this macOS-only case.

## Independent K mutations and compiler identity

The reviewer rejected K1–K4 and K6–K8. [K5](oracle/mutation-survivors.tsv)
swaps the null-record and range checks. The C export has u8 and u16
inputs. The JNI export supplies a record. No public call can violate
both conditions. That equivalence applies to the public entry points.
The K helper can receive broader arguments. K5 was outside the lane's
sample, so its explanation is separate from the kmutate ledger.

The previous executable hashes differed across Linux and macOS. Both
were built at 335a4d45 and both reported 446 approvals and 390 residual
checks. The new run records the current compiler separately from the
archived mutation results. The four base files are unchanged from 006
and byte-identical to 007. Poll-loop counts vary with scheduling.

## Earlier controls for calling K while discarding its answers

`./check.sh integrate` and the full check now run
[47 isolated result changes](oracle/controls.py) across 15 bindings.
The inventory includes every export from ffi.lsrk and wake.lsrk, every
binding called directly by those adapters, and ls_lookup through the
session accessor. Changing that set without updating the controls fails
integration.

For each of eleven tests the disposable control binary must first pass
and report a completed call to the target. A fresh process then changes
one result after K returns. The selected fault must fire and that exact
test must fail with Rust's test failure status. A build error, signal,
timeout or absent call fails the check. A passing test on a changed
answer counts as an ignored result. [Evidence](evidence.json) maps each
fault to its test under `rung3.wrong_answers_refused`.

| Audit substitution | Results changed individually | Check |
|---|---|---|
| A2. Compute the JNI listener port and status in Rust | ls_id_ok, ls_ffi operation 2, ls_lookup, ls_status, ls_jni during the lookup | Original JNI primitives test. A bind or close in the same test cannot trigger a lookup fault. |
| A3. Build the C record and status in Rust | ls_publish status, id, port and family separately, plus ls_family after insertion | Original C bind, close and destroy test |
| A4. Set up the Unix pair in Rust | ls_backend on Unix, ls_pair transition to nonblocking mode | Inspect the listener's O_NONBLOCK flag after the real pair operation |

In the previous round I applied A2, A3 and A4 together in a scratch checkout. The 40 local
and eight dependent tests still passed, as did the invocation checks.
Integration then exited 1 with `wrong K answers ignored`. It named four
port results, five publication results and both Unix results. The
replacement still used the session accessor's ls_lookup answer.

The other original controls exercise id and status on close, JNI bind, C
bind, close and destroy dispatch, poisoned lock recovery, peer matching,
signal, poll priority, the three wake arguments and fallback error text.
The [lock test](oracle/ffi_controls.rs) uses a poisoned result directly
so a bad recovery command can fail safely inside a Rust test. The
[wake tests](oracle/wake_controls.rs) observe the port and timeout
passed to the OS, inspect a received byte and allow only one blocking
accept on the private rendezvous. The actual fallback body is compiled
under a second name on Unix. These four earlier cases and the four new supplemental tests are excluded
from original suite counts. They give no live Windows or unsupported OS
coverage. Each control checks a particular use of a result. Other call
sites and branches can still have gaps.

### Earlier F1. Skipping K

The [per-invocation trace](oracle/entries.py) still checks the ordered
calls of each C and JNI export, including nested calls and early returns.
The A1 substitution returns the right port in Rust. Its original JNI
test must pass, then the trace validator must reject the lookup that
recorded only ls_lookup. The five earlier binding bypasses must also
fail their five named tests. These checks run before the new controls.

## Earlier port-digit finding. A colon accepted as a port digit

I added Rust answers for `localhost::` at port 10, `127.0.0.1:8:` at 90
and `[::1]:1:` at 20. Rust rejects all three. Adjacent valid cases end
in 9 and include a leading zero. The scratch M2 edit in authority.lsrk
changed `c>57` to `c>58`. Replay then failed tests 252, 253 and 254
on all three arms. The full check repeats the edit and requires a
failure for each malformed spelling.

The [generator](oracle/generate.rs) now also checks a trailing colon
against the port computed by treating it as ten. This adds 142,858
comparisons inside the original million iterations. It exercises each
host spelling and decimal prefixes from 0 through 6552 without relying
on accidental equality with an unrelated random port. In a separate
probe I compiled this loop and the original Rust host predicate against
each library. The unchanged library passed. M2 failed on the first
generated case, `localhost:0:` at 10, returning true where Rust returned
false.

## Previous update 7 verification

I ran `./check.sh reuse` on a clean archive of e3501bc7b7 with
the published snapshot, then compared all 132 archived crate files
against their original hashes. The archive stayed unchanged.
A separate `./check.sh build` with RUST_TREE, EXACT3_BASE and LANE_ROOT
unset produced the same joined source.

* The compiler pin was `3214567e49a7c269f30b969994aa3e2fde1541a2`.
  The executable SHA-256 was
  `4ddf376a188259dc9e37f3d015c5338e0a55510a6a1b0b646e5bbfadb9dbdaf4`.
  Lean approved 448 sites and retained 388 checks.
* All 291 Rust vectors and 23 private checks passed on O3, ASan/UBSan,
  Pilot and Wasm. The generator completed one million iterations plus a
  20,000-pair reverse-order query. Port inversion and port digit mutations
  failed 51 and three cases. Each test report had status complete.
* [Tests](oracle/cases.tsv) passed 40 local cases with calls in 35 and
  eight dependent cases with calls in three. The Swift test passed
  separately on macOS arm64. A1, the five skipped bindings and all 47
  individual result faults were refused.
* [The archived sweep](oracle/scan.json) retains the earlier compiler
  pin `335a4d4504eec71fe52b2eec6c4cfcbad0c7b039` and its executable
  digest. All 132 edits across 13 files were refused in that run.
  No K text, vectors or replay tests changed. In scratch I changed six
  files individually, covering source, vectors, tests, report, driver
  and Wasm runner. Each edit invalidated reuse.
* The repository gate timed out at 60 seconds. All four checks passed
  separately. The Linux audit covered the previous revision. Windows
  and unsupported targets have no live coverage here.
