# Session launch

## Integration

The 16-group archive at 3225fb7484 builds with launch appended. At
31a620780c the current assembly stops in checks/oracle/stage.py at
`AssertionError: vendor/contract/syntax/members/test_steps.lsrk`.
Refreshing stale inputs in scratch exposes a second error at line 22340
of the staged library. Both hosting/operations.lsrk and
host_edits/style.lsrk declare SesHostOffer with different fields.
The other groups and the shared assembler were left unchanged.

Compilation, core construction, origin writer launch, state and host
dispatch still depend on provider APIs. Tests in
session/tests/support/mod.rs:40 write a literal /tmp path outside this
lane. Use a guarded unmodified control and report a second run redirecting
only the helper to TMPDIR, without crediting it as unmodified.

## Friction

The arm64 gap in lib.rs computes `b.y - (a.y + a.height)`.
A direct `f32_to_bits(gap)` produced 0x7fc00000 on case 26 where
Rust returned 0x7fc00001. K now checks the signaling and quiet NaN
operands first in ses_launch_gap_bits. The comparison now checks NaNs by
class and all other results by bits. A raw arithmetic mode that
retains the target payload would remove this extra dispatch.

The first search for a connection used `while lo<hi`. The seeded
`lo<=hi` did not terminate on an empty search interval. A bounded
32-step search covers all positions of a u32 length and gives the
mutant a deterministic ending. An inferred loop variant would be
useful here.

The following diagnostics describe earlier compiler attempts.
The group checks are authoritative for the current compiler.

Compiler 3214567e rejected this nested update in the startup continuation
derived from session/src/startup.rs.

```
record Serial:
	serial: u64
record Frame:
	request: Serial
fn bump(edit f: Frame) -> bool:
	f.request.serial+=1
	return true
```

The original diagnostic was `K line 127: invalid assignment target`.
The code now uses `f.request.serial=q.serial+1`, where q is the saved
request. The compound form would keep the edit on one path.
The test driver also requires labels even on adjacent boolean literals
in a call. Naming run_ok and closed_ok clarified the precedence cases.

For Waiting and Held in session/src/lib.rs the first arena used a
boolean flag and updated a link in a single statement.

```
pub record Slot:
	live: bool
	next: u32
@export_abi
pub fn update(edit rows: Slice[Slot]) -> bool:
	if rows.len==0: return false
	rows[0].next=1
	return true
```

The linked list got `K line 34: invalid assignment target`. With
whole-row stores the next diagnostic was `[LSR1003] edit Slice[SesLaunchSlot]: SesLaunchSlot.live needs a fixed-width numeric type or ordinary numeric record`.
The code now edits a local copy and stores the whole row with u32 flags.
For a shorter test loan `a.as_mut_slice().take_mut(2)` on a fixed row
array got ``[LSR0107] unknown method `as_mut_slice` for this receiver``
and `[LSR0107] unsupported call target in K`. A second smaller fixed
array works. Direct field edits and prefix loans of numeric rows would
keep the short-buffer test and adapter closer to the original.

## Remaining source paths

### session/src/lib.rs, 1,325 lines held at partial

The missing capability is ownership and invocation of a retained
foreign environment across actor messages. Run
`$LASER check repro/launch-callback.lsrk`. Compiler 3214567e reports
`K line 3: expected one typed field per line`. A named operation passed
to a synchronous K function covers a closed visitor. Verifier at
lib.rs line 66 is an arbitrary Arc with captured state that must live
until the session releases it. Rust still owns the registration.
A session-scoped provider registry with typed effects could also
supply this capability. Merely accepting the field would leave the
provider implementations to be ported.


For lib.rs, K needs the resident actor's owned engine and operation
dispatch, running host and journal operations, and origin admission
and shutdown. The group table assigns these to resident, hosting and
origin. All three groups have partial implementations. In state.rs
resident retains Engine and its factory and typed Seen, Reply and Entry
payloads. The shared registry supplies a protocol for repeated engine
creation and disposal. It requires an actual host closure and payload
pools. In hosts.rs hosting keeps carrier callbacks, channels, undo
payloads and JSON handling. In origin.rs origin keeps CompiledCollection,
Collecting and the partition worker.
The typed CoreEngine traits, callback captures and native stream
handles and inbox operations still execute in Rust. K controls admission, pending
reply allocation and retirement, wake policy and close ordering.
Rust retains message decoding, native payloads, dispatch effects and
ReadDir and filesystem calls. K owns traversal and the stream index. A production adapter would also need session-scoped
registration for all opaque borrows.

### session/src/startup.rs, 193 lines held at partial

The missing capability is a provider-owned typed compiled plan and
source map that can be borrowed across launches. Run
`$LASER check repro/launch-plan.lsrk`. The diagnostic for a minimal
variable-length field is `K line 3: public record fields require a
fixed-width integer, float, bool or shared record`. An arena index
works for the descriptor. Plan and SourceMap must still come from a
provider with a complete schema and lifetime contract.

For startup.rs, the Contract mapped compile, complete typed Plan and
source map, prepared origin collection, mapped engine construction
and actual carrier registrations have no end-to-end K providers
with the session interfaces. The Rust adapter holds these slots and
the actual pair of provider objects. K owns suite publication,
reuse and refusal. The Rust OnceCell has been removed.
The current adapter exceeds forwarding-only scope.

## Fixture and upstream failures

Both unmodified session suites failed the same 195 cases. Many
integration fixtures fail with `Operation not permitted` at
session/tests/support/mod.rs line 42. The literal /tmp/exs- directory
escapes the lane. Other existing failures include edit, state and host
tests. See evidence.json for both full command outputs. The configured
browser package was unavailable. No tool installation was attempted.

Even after redirecting the shared directory, the stock origin_module
case verifying_accepts_a_concrete_launcher_in_an_arc stops at line 68
with `not within the bound; last seen: no node has test id module-failed`.
The fixture supplies app.ts and no data/Cargo.toml. The inline branch
at startup.rs line 170 wins before the supplied process launcher.
The same failure recurred in a repeat of the whole stock target.
Changing the pin's behavior or the test belongs with the crate owner.

The linked origin_module target reproduced that same failure on both
runs. Its Calls assertion cannot execute past the failed wait. The
other 17 cases passed in both configurations using the lane fixture.

### session/tests/origin_module.rs, 803 lines held at rung 0

The missing prerequisite is a consistent stock launcher expectation.
This is a fixture conflict, with no compiler feature requested. Join
repro/inline.lsrk after startup.lsrk with the shared types. The test
passes on all three native test arms and selects operation 17. The
separate oracle/tail.py driver extracts the exact app and Wait and
Calls inputs from the pin, records the timeout as data, then executes
Calls and closes. Both binaries reported one answered call. The test
expects `failed: heading: the fixture's launcher refused`. See
oracle/tail.json. The unmodified assertion remains in the Cargo run.

The supplemental `./check.sh origin-control` confirms both predicates.
Removing app.ts alone, or keeping it and adding an empty data/Cargo.toml,
selects the supplied process launcher. Both variants pass the original
Wait, Calls and settlement assertions on stock and K. The unchanged
input takes neither route. A passing run needs the owner to resolve
whether the fixture should request a process carrier or expect the
inline answer. The variants remain diagnostic only.
