# Session commands blockers

## Reference failures

The unmodified Exact3 pin fails 11 default exact-session cases. One is
the engine Notes walk at session/tests/notes_cli.rs:34. Reproduce in a
scratch copy with the prebuilt exact CLI and EXACT_SESSION_TEST_PREBUILT=1.

    cargo build --offline --locked -p exact-cli --bins
    cargo test --offline --locked -p exact-session --test notes_cli -- --include-ignored --test-threads=1

The walk stops at command 34, lookup app.contract:80. The named step
"lookup what is not mounted" expects success. The pin returns
session.no-target. Line 80 of apps/notes/app.contract contains
"list: Note[]" in an injection. Five later fault expectations therefore
fail at that earlier step too. The full interface suite also has failures
at interfaces_cli.rs:330 and :664. The default package and supplementary
failure lists and assertions are recorded separately in evidence.json.
Changing the pinned fixture, tests or oracle would invalidate this comparison.

## Friction

These probes use compiler 3214567e49a7c269f30b969994aa3e2fde1541a2.
From examples/exact3/session/commands run "$LASER" check on each path.
The files are deliberately outside sources.order.

### Calling the test driver

session/src/cli.rs:29,35 and the read callback passed by authored_test
to session/src/test_driver.rs::run_case<T> take an impl FnOnce.
The latter consumes a TestResult while borrowing a mutable Client and
can return an arbitrary T with a String error. Even a scalar version
cannot be written as a callback field.

```k
record SesCliRun:
	action: fn(u32) -> u32
```

    repro/callback.lsrk: K line 2: expected one typed field per line

I wanted a checked once-only callback with a loan scoped to its call.
I used serial-numbered SesRequest and SesCompletion for the operations
that have fixed payloads. The existing generic driver invocation and
its returned tuple stay Rust. A shared invocation registry with a typed
read-result pool could remove this dependency without a compiler change.

### Keeping an outcome across calls

The command returns exact_op::Outcome with text, JSON and a list of
diagnostics. Even borrowing a message in a public return record fails.

```k
pub record SesCliOutcome:
	message: Slice[u8]
```

    repro/outcome.lsrk: K line 2: public record fields require a fixed-width integer, float, bool or shared record

I wanted to return a checked span backed by the request owner, or a
typed outcome key with a release operation. I used mutable byte loans
and returned lengths for messages. The Rust caller retries on short
capacity and constructs String, Diagnostic and Value. Shared operation,
answer and outcome stores are needed to remove that owner in this lane.
The driver, waits, transport, inspect and session API coverages still
leave the corresponding live values and callbacks in Rust.

### Build and linkage

The harness initially found "the crate exact_engine_api requires panic
strategy abort which is incompatible with this crate's strategy of
unwind". Matching Cargo's release profile with -Cpanic=abort fixed it.
Named imports such as `from "../types.lsrk" import SesRequest` belong
before any joined body. I wanted file-local imports in each fragment
and used one import header in the first source instead.

## Full session build

The full assembler stopped in checks/oracle/stage.py:20 with
"AssertionError: vendor/contract/syntax/members/test_steps.lsrk".
That provider belongs to checks. The commands dependency assembly of
archive, waits, transport, driver, inspect and commands builds on
native64 and wasm32. No sibling provider or shared type was edited.

## Isolated hourly tests

support/mod.rs:919 invokes its own binary with --exact NAME --nocapture
without forwarding --ignored. The parent printed "test result: ok. 10
passed; 0 failed; 0 ignored; 0 measured; 19 filtered out" in 0.19s.
The initial counter treated filtered summaries as nested, reporting
"hosts_cli hourly 0 pass 0 fail" followed by AssertionError. Inspecting
the subprocess launch exposed the skipped bodies. Running one fresh
process per name with EXACT_SESSION_CASE set and --exact NAME --ignored
yields eight passes and two failures on both builds. A named-host reopen
stops at the same unmounted lookup and hosts_cli.rs:956 reports
"assertion failed: !refused_edit_writes_nothing(\"hstyled\", host, seed)".
The individual unmodified test outputs are in hosts.json.

## Support files

The two malformed-anchor cases in session/tests/interfaces_cli.rs:184
and :200 panic inside the Rust fixture builder before there is a CLI
input. The shared proxy in support/mod.rs also serves cases that only
issue transport calls. The real iOS walk in session/ios/tests/cli.rs
needs an Apple simulator. The Linux runner can exercise named hosts
and Chrome, but cannot provide that simulator. These helpers remain
Rust under the group plan.

The real browser CLI in session/web/tests/cli.rs:144 also stops at
"lookup what is not mounted" after 79 commands on both binaries.
web.json contains that failure and the two successful interface walks.

## File limits after the batch port

### session/src/cli.rs (1,453 lines, partial)

Full replacement needs a live typed invocation shared with the client,
driver, waits and inspection code. Without that contract a K row cannot
identify a Rust-owned operation, receive its typed answer, release its
payload and publish a complete outcome on every exit. The count is the
size of the blocked coverage row. The [callback](repro/callback.lsrk) and
[outcome](repro/outcome.lsrk) probes above illustrate the boundary.
Named operations now handle noncapturing predicates such as the work
filters. They cannot retain the driver's borrowed client. A numeric key
is sufficient once the producer and consumer publish and release the
same typed store. See [the requested interface](NOTES.md).

Rust still builds JSON and typed diagnostics, holds the live work and
reply payloads, dispatches Client::call, performs std::fs and process
calls, and runs the Contract callbacks. Multi-gigabyte text is also
unverified. A single byte loan ends at u32::MAX. In particular a reason
plus all close messages must fit one output loan. The work selector can
span multiple key pages and the turn scans have no 64-turn limit.

## Additional friction

* A bool field in an ordinary record slice produces LSR1003. Run
  `"$LASER" check repro/flags.lsrk`. I used u32 for occupied and warning.
  The desired K is a boolean field in the same row.
* `turns.as_slice().tail(1)` and `.take(0)` on a record slice produced
  LSR0107 (unknown method). The Rust caller lends subslices. A K test
  writes a new first row before its second scan.
* [The small clock projection](repro/clock.lsrk) optimized a no-op into
  an addition of negative zero on x86-64. Building it with
  `--release --lean --emit-abi . --static-lib libold.a` and passing
  (0x7ff6746e449a7ced as f64 bits, 1, 11, 1.0) returned bits
  0x7ffe746e449a7ced. The initial million-input run stopped at
  row_inputs.rs:21 with 9222937103847554285 versus 9220685304033869037.
  Moving the addition guard first preserved the idle value. With two
  different NaNs on an accepted seek, native K then returned the second
  payload and Rust returned the first. [The fix](clock.lsrk) quiets the
  accumulator explicitly on this branch. I want a returned argument to
  retain its bits without guard reordering. Both probes now pass on the
  lane host. Other architectures have not been compared for NaN payloads.

### session/tests/support/mod.rs (937 lines, untouched)

The missing capability for full replay is a real Apple simulator host.
The test at handles_ios.rs:39 uses Scratch and exact_binary to run the
Notes and Hello opens, then measures an actual handle deadline and
checks the host lease. This machine is Linux x86-64 without xcrun.
Run `./repro/handles.sh` for the [minimal portable part](repro/handles.lsrk).
It stages the real K options module in scratch. The three engine,
blocking iOS and handled iOS choices pass. This does not start a device.

The group plan keeps the test fixture in Rust. UnixListener::bind,
UnixStream::connect, std::thread::spawn and the Engine stub also serve
tests that make no command call. For example engine_client.rs:436 takes
a revision twice through Client. The transport group reports separate
coverage for that test. The commands group cannot claim those calls.

### session/tests/support/walk.rs (816 lines, untouched)

This walk needs a successful lookup for the unmounted declaration.
At lines 349–352 the Rust fixture requires verdict pass, turn 13, an
empty nodes array and declaration line 80. The [recorded command](oracle/notes_cli.jsonl)
returned findings, turn 13 and session.no-target instead. Run
`"$LASER" test repro/walk.lsrk --json` for the first distinguishing
guard. The K probe accepts the intended verdict and rejects the actual
one. The separate suffix experiment only covers the engine. A full
carrier comparison also needs the real iOS host described above.

### session/tests/support/walk-fixtures.rs (82 lines, untouched)

The missing input is a command invocation for a rejected fixture.
interfaces_cli.rs:184–222 calls feed or notes inside catch_unwind for
zero and two occurrences of an anchor. The assertion ends each case
before a CLI can start. Rust owns those fixture assertions under PLAN.
Run `"$LASER" test repro/anchors.lsrk --json` to reproduce the first
guard with zero, one and two columns. The guard checks remaining bytes
before eq_at, which otherwise traps on a short suffix. The test only
isolates the condition. It cannot turn a caught Rust panic into a
command replay. No compiler feature is needed for these three helpers.
