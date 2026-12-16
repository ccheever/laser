# Local server audit response

The review of 7ed7c602a found two gaps in the checks. Both reproduced
on copies of the adapter or K source. The reviewed implementation
already matched Rust on the reported inputs. The K logic, integration
adapter and original Rust tests are unchanged in this response.

## F1. Calling K while discarding its answers

`./check.sh integrate` and the full check now run
[26 isolated result changes](oracle/controls.py) across 15 bindings.
The inventory includes every export from ffi.lsrk and wake.lsrk, every
binding called directly by those adapters, and ls_lookup through the
session accessor. Changing that set without updating the controls fails
integration.

For each of seven tests the disposable control binary first has to pass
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

I applied A2, A3 and A4 together in a scratch checkout. The 40 local
and eight dependent tests still passed, as did the invocation checks.
Integration then exited 1 with `wrong K answers ignored`. It named four
port results, five publication results and both Unix results. The
replacement still used the session accessor's ls_lookup answer.

The remaining controls exercise id and status on close, JNI bind, C
bind, close and destroy dispatch, poisoned lock recovery, peer matching,
signal, poll priority, the three wake arguments and fallback error text.
The [lock test](oracle/ffi_controls.rs) uses a poisoned result directly
so a bad recovery command can fail safely inside a Rust test. The
[wake tests](oracle/wake_controls.rs) observe the port and timeout
passed to the OS, inspect a received byte and allow only one blocking
accept on the private rendezvous. The actual fallback body is compiled
under a second name on Unix. These four supplemental cases are excluded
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

## F2. A colon accepted as a port digit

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

## Update 6 verification

I used `./check.sh scan` on the lane and `./check.sh collect` on a
clean archive of a1acff23f with the same target. Collection verified the scan
inputs and compiler identity. It repeated the build, Rust harvest,
comparison, replay, integration and negative controls. All 127 archived
crate files kept their original hashes. The separate `./check.sh build`
without a Rust tree produced the same joined K source.

* The compiler pin was `335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`.
  The executable SHA-256 was
  `e9f79d2493c8f9fe6ecff1545f2255cadd1cbaeaf888cc0112f23058d095e706`.
  The build approved 446 Lean sites and kept 390 checks. The runner
  records the measured executable digest because builds at one pin can
  differ. Poll-loop counts also vary with scheduling.
* All 291 Rust vectors and 23 private tests passed on O3, ASan/UBSan,
  Pilot and Wasm. The generator completed one million iterations and a
  separate 20,000-pair query. Inverting port equality failed 51 cases.
* [Per-file sampling](oracle/mutations.tsv) rejected all 132 edits to 13
  local files, including 40 each in FFI and wake, with no timeouts.
* [Original tests](oracle/cases.tsv) passed 40 local cases with K calls
  in 35, eight auth-session cases with calls in three, and the separately
  invoked Swift case. There were 34 C and 11 JNI invocations. Dropping
  one invocation trace for each export or dropping each of the three
  wake argument codes triggered all 12 expected trace failures.

[Coverage](coverage.csv) restores ffi.rs and wake.rs under the host
effect rule after the negative checks. Rust retains pointers, locks and
OS effects. The typed serde, schema, JSON and borrowed door work keeps
callback.rs, lib.rs and server.rs partial. Update 6 accepts a function
parameter on a private K helper. An exported callback parameter still
fails with LSR0105. The u32 workspace limit remains. Only macOS arm64
ran here. Independent verification belongs to the coordinator.
