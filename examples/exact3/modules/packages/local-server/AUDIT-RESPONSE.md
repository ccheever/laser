# Local server audit response

The review of 74a884c05 found no differing answers. It refuted the
integration evidence for ffi.rs. The changes below leave the K algorithms
and all original Rust test files unchanged.

## F1. A Rust port lookup passed the JNI integration check

The earlier check pooled binding names across a test. Other JNI calls
could therefore supply all the expected names. Counting any K call in
the lookup would also miss this substitution. The Rust session accessor
calls ls_lookup even when Rust handles the JNI decisions.

[The harness](oracle/entries.py) now inserts a scope into every exported
function of the disposable FFI overlay. A [thread-local stack](oracle/entry_trace.rs)
keeps concurrent callers separate and attributes a nested C call to
both the C entry and its JNI caller. A call is recorded only after the
generated binding checks the K return status. On return, including an
early return, each invocation produces its own ordered trace.

The check requires all four C exports and all five JNI exports. It checks
the operation passed to ls_ffi and the required calls for each invocation
before aggregating counts. Both the live and unknown listener cases must
record ls_id_ok, ls_ffi operation 2, ls_guard, ls_lookup, ls_status and
ls_jni in order. The counts by trace are in
[evidence.json](evidence.json) under
`rung3.exact-pkg-local-server.entries`.

Two checks cover A1.

* In a separate copy I replaced nativeListenerPort with the Rust
  null-handle, signed-id conversion, session lookup and port/status logic.
  The original JNI test passed. `./check.sh integrate` exited 1 with
  `AssertionError: nativeListenerPort` and only ls_lookup in its trace.
* Both `./check.sh integrate` and the full check repeat that substitution
  in scratch. The original test must return correct answers, then the
  same trace validator must reject nativeListenerPort specifically.
  See `rung3.rust_only_port_refused`. The five existing wrong-answer
  binding faults must still fail their named Rust tests.

The wake caveat concerned three operations sharing ls_wake_arg. The
harness now checks the actual operation numbers separately for poll
timeout, signal byte and TCP port. The counts are in `wake_arguments`.
Windows and unsupported host branches still have K replay only.

## F2. Mutation coverage and compiler identity

The reviewer did not run the lane's mutation campaign. The review's
eight independent K faults were all refused. The lane reruns kmutate on
every local implementation file. [The report](oracle/mutations.tsv)
lists the exact edits and outcomes. The sampling budget is 40 each for
wake and FFI and up to five for every other file. This is a sample.

The audit machine and lane had different executable hashes for the same
update 4 commit. The lane measured 1f6ab31c… and the reviewer reported
9e21113d…. The check prints the actual commit, binary SHA-256 and Lean
counts, and saves them in evidence.json. Split collection now checks
the executable digest in addition to the pin, test program and driver.
A compiler update during the response required a fresh run.

## Results from the fresh archive

The full check passed on compiler 91ed8193 with rustc 1.100.1 (20ddd0171 2026-11-25).
The executable SHA-256 was
`c82d963c08cb60c75dfc8cb48b6f075ed29131ace46637c71ca8e2573a26e438`.
The check recorded 34 C invocations and 11 JNI invocations, including
nested calls. Both observed port lookups completed the six required
decisions. The Rust substitution recorded only ls_lookup. In a separate
check of the captured log, removing one invocation’s events per export
and dropping each wake operation individually triggered all 12 expected
failures.

All 132 sampled faults across 13 K files were rejected. None timed out.
All 308 replay cases passed on the three native arms and Wasm. The
seeded comparison completed one million iterations. The original suites
passed 40 local and eight dependent tests, plus the Swift test run
separately. All 124 archived crate files remained unchanged. The
repository-wide npm gate exceeded its 60-second budget. Running its
four checks separately succeeded.

## Environment and remaining scope

The reviewer's native link error did not reproduce on the lane machine.
The runner uses tools from the environment and supplies closed stdin to
compiler commands. No SDK or tool installation path is embedded.
`./check.sh build` works without a Rust tree. Use `./check.sh` for a
fresh checkout. `./check.sh collect` requires a completed
`./check.sh scan` in the same target.

[Coverage](coverage.csv) leaves callback.rs, lib.rs and server.rs partial.
Rust still supplies serialization, typed JSON and schema projections,
and calls on the borrowed live door. The u32 workspace limit remains.
The lane run covers macOS arm64. The coordinator owns independent
verification and any rung 4 assignment.
