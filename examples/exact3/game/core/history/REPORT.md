# History group results

The closed Scene example is complete. Three source paths have runtime
substitutions and the two Rust test paths have partial replays.
The six rows cover 3,004 Rust lines at the pin. Only 18 lines belong
to a completely replaced file.

| Highest rung | Paths | Rust lines in those paths |
|---|---:|---:|
| 3 complete | 1 | 18 |
| 3 partial | 3 | 1,341 |
| 2 partial | 2 | 1,645 |
| 1 or 0 | 0 | 0 |

## Second audit

The review confirmed the complete example and the five partial rows.
This pass pins every source binding independently, refreshes the wire
provider, covers the swapped tag 3 arguments, streams diagnostic text
across the u32 ABI and handles macOS SDK and stock test failures.
The Rust comparison found and corrected a further difference in the
backlog after a caught overflow. The native adapter now commits K's
returned state before raising that error. See AUDIT-RESPONSE.md for
each regression and the limits of host testing.

## Shared provider results

The three requested rows gained coverage. None met the complete-file
or whole-test replay requirements. K handles the six scalar codecs on
the native adapter path. The differential suite exercises the closed
game implementations, including failures and restore. The unchanged
Core and Drift suites still execute mixed K and Rust.

| Row | Additional K behavior | Missing for a whole row |
|---|---|---|
| tests/edges.rs | Signed event batch and pending token recovery, scalar refusals, Cache rejection before an empty rebuild | Unbound game and error callbacks, custom migrations, asymmetric codecs and failing resource drops |
| src/sim.rs | Registration, shapes, setup, admission, tick, restore, presentation and view for the published bindings, typed rebuild pass and live scalar codecs | Other registered games, typed stores, non-scalar evolution plans, supplied operations and custom rebuilds |
| tests/poison.rs | Interrupted Field tick retains the guard and failed Resize view retains the camera for retry | Brittle and Touchy bodies, original panic payloads, real unwinds through components and destructors |

The two other partial source files still need their providers.
See NOTES.md under “For the lead” for the requested interfaces.

## Checks

- The unchanged Update 6 run on 335a4d45 is archived in
  oracle/update6-baseline.json. The current Linux run used compiler
  3214567e and rustc 1.100.1. The default check rebuilt native64 and
  wasm32 with Lean. Both targets have 688 approved and 365 residual
  sites. See evidence.json for hashes and the exact pin.
- 166 frozen observations, 47 private tests and 24 supplemental cases
  passed on optimized native, forced ASan/UBSan, Pilot and freestanding
  Wasm. A second three-arm run passed all 237 using direct imports from
  the lead modules. All 47 primary and 6 edge mutations failed named tests.
- The seeded differential checked one million inputs each for Identity
  read, Identity write, Signed float decoding, diagnostic formatting
  and twelve scalar codec entries. It also checked the exact refusal
  text for each scalar type. All four overflow and debug combinations
  matched on 24 rows apiece. A 4 GiB PressLimit action produced
  identical streams of 4,294,967,382 bytes.
  The production Wasm and native example each matched 26 Rust hashes.
  The release Wasm Content comparison invoked K and returned E0494.
- The audit rejected 23 bypasses, covering each of the 22 source
  bindings and the example export. The actual suites used production
  bindings without the audit controls. Core passed 887 and ignored 19,
  including 24 passing edge cases and 14 passing poison cases. Drift
  passed 16 and ignored 0.
- The audit sweep ran on types.lsrk, control.lsrk and sim.lsrk. Of 818
  mutations, 808 were rejected and 10 had equivalent behavior. None
  timed out. See mutation-survivors.tsv and oracle/audit-sweep.json.
  The other eight implementations retain their prior records in
  research.md on 9d7587d8 and 3214567e.
- The combined Core build joined 244 files. Lean approved 7,418 of
  13,333 sites with 5,915 residual on both targets and Wasm exported
  all 888 public functions. Rebuilding History from a tracked Core
  archive without a Rust tree or existing cache produced identical K.
  Repository checks passed, including 22 budget tests, issue formatting
  and the LLP reference scan.
- The lead ledger with --groups --newlines accepted 166 unique rows.
  The six assigned paths match their newline counts and K source files.
  The Python 3.9 grammar probe ran on Linux. No Python 3.9
  interpreter or Mac was available here.

The earlier nine paired batches of 128 empty Scenes had a median of 1,165,360 ns
for generic Rust and 3,605 ns for specialized K. The second Rust
control had a median of 2,676,017 ns. The Rust allocator recorded
1,005,056 bytes per Rust batch and zero for K. The timings apply to
the closed empty game only. See oracle/3214567e.csv.

## Remaining work

The estimates below count the inclusive regions affected by a blocker.
They include some operations already ported. They are separate from
the whole-file coverage totals.

| Path | Estimated lines affected | Capability still required |
|---|---:|---|
| src/checkpoints.rs | 189/292 (65%) | Restore the typed payload behind any registered checkpoint slot. Rust still holds the store pages, resources, arguments, content and capability values and executes their destructors. |
| src/sim.rs | 616/868 (71%) | Supply each registered game's implementation. Schema construction, typed callbacks, world effects, frame transactions and counters still need concrete providers. |
| src/sim/types.rs | 81/181 (45%) | Materialize provider metadata with the original derived traits. Rust still supplies live shapes, column stats, fragments and schema evolution. |
| tests/edges.rs | 878/1,017 (86%) | Provide the remaining registered fixture worlds and their custom migrations. Signed, Uneven and Keeper have closed replays. Rust still runs the full loader and user hooks. |
| tests/poison.rs | 628/628 (100%) | Execute actual unwinds from fixture code. K compares failed completions, drop prefixes and recovery. Rust still unwinds through clone, drop, equality and presentation. |

The next integration step needs closed game implementations and payload
providers for the same retained roots. The lane blocker log includes
the line ranges and compiler diagnostics. The five negative K examples
in repro isolate the unavailable direct forms. No compiler, lead,
provider or shipping Rust files were edited. The lead ledger now leaves the six History paths to the group.

The group files are under laser/examples/exact3/game/core/history
relative to the lane root. See coverage.csv, evidence.json,
research.md, oracle/3214567e.csv and the reproduction steps in README.md.

## Failure history

The following are failed checks and diagnostic probes during development.
The earlier function-parameter restriction was lifted. Stored callbacks still fail.

```text
[LSR0005] expected type; found `fn`
[LSR0102] unknown K function `catch_unwind`
history.gc_physics_baseline failed certify no_trap
wasm32 clang failed (exit status: 1)
wasm-ld-18: error: undefined symbol: memmove
AssertionError: [LSR0102] unknown K function `gc_events_pending_reserved`
[LSR0102] unknown identifier `GC_QUEUE_INVALID`
error: environment variable `CARGO_PKG_NAME` not defined at compile time
error[E0308]: mismatched types, expected `()`, found `bool`
test every_test_file_is_registered ... FAILED
error: Bun 1.3.14 is older than the pinned Bun 1.4.5
test result: FAILED. 558 passed; 1 failed; 17 ignored; 0 measured; 0 filtered out
```

Whole-word hashing recovered the proof. Large nested capture copies
produced five missing memmove references. Size optimization failed too.
Field construction fixed the freestanding build. The mutation driver
now reads the same provider declarations as positive replay. The
fixture recorder gives components! the actual package name and returns
unit after despawn. The adapter selects the installed pinned Bun.
The registration test passed unchanged. The earlier poison count
parser also needed to match Cargo's actual suite output.

```text
SURVIVED checkpoints.lsrk:89  or -> and
SURVIVED sim.lsrk:59  or -> and
SURVIVED sim.lsrk:59  false -> true
SURVIVED delivery.lsrk:21  s.fork -> true
SURVIVED delivery.lsrk:24  true -> false
```

All five findings acquired tests. On the final seed-1 samples, kmutate
reported 5 refused, 0 timed out and 0 survived in each of six files.
This is a sample of 30 faults. See [research.md](research.md) for the
private state tests and the nine paired baseline samples.

An initial ledger consistency check raised `AssertionError` when it
added one to each newline total per PLAN. The six BRIEF counts agree
with the actual newline counts. The group uses 3,004 and the aggregate
counts an additional terminal empty line per file, giving 3,010.

## Update 3 failures

```text
SyntaxError: unmatched ')'
assertion `left == right` failed: display 89 17 16051330573011412420 5427337570942515215 [93, 125, 102, 111, 111] 768
  left: None
 right: Some(...)
error[E0502]: cannot borrow `sim` as mutable because it is also borrowed as immutable
error[E0425]: cannot find value `SKIP` in this scope
error[E0593]: closure is expected to take 2 arguments, but it takes 1 argument
error[E0599]: no method named `inject_unsound` found for struct `exact_game_core::Sim` in the current scope
```

The Python driver had an extra parenthesis. Display applied a tag-width
guard to the unused second word of Reshaped. The correction narrows
the guard to the three tagged variants. The scenario clones its initial
lifetime before mutating the simulation. The generated nested module
imports its audit state explicitly. The frame observer now takes both
arguments. The standalone probe needed the same release flags as the
reference library when compiling the fixture.

```text
hier::reads::every_free_function_of_the_crate_that_takes_a_world_takes_a_key ... FAILED
hier::reads::seeded_a_free_function_that_reads_a_world_with_no_key_is_refused ... FAILED
core/src/history.rs: No such file or directory (os error 2)
test result: FAILED. 557 passed; 2 failed; 17 ignored; 0 measured; 0 filtered out
```

The first full run exposed a public audit-only re-export in the scratch
crate. The API tests followed it to an inline module. The adapter now
limits those exports to the probe build and restores the private module
and original generated ABI for the unmodified suites. Both tests retain
their original source.

## Audit and load diagnostics

The initial run with a positional-only zip reproduced the reviewer's
Python compatibility issue. The new helper rejects mismatched lengths
before pairing the fields. The old release Wasm content arm also failed
to compile. The new probe imports the K function through a bridge
between the two Wasm memories. The direct Player test failed until the
K entry checked the same upper bound as the Rust type.

```text
TypeError: zip39() got an unexpected keyword argument 'strict'
error[E0599]: the method to_string exists for reference &Fragment, but its trait bounds were not satisfied
undefined symbol: laser_gc_history_display
FAIL test_gc_history_domain_limits: Return(Bool(false))
contract clauses belong before the first statement
[LSR0105] a sum cannot be used as a scalar
expected binding name
wasm-ld-18: error: undefined symbol: memmove
```

After LSR1003 on buf and pins the tests reuse an existing loan or
a separate buffer. They declare facets first and match the sum. The detached owner used a reserved
binding and forwarded a whole simulation. Using a different name and
constructing the fields at publication fixed those builds.

The first sweep left 151 of 1,339 changes passing. The original two
missing guards now yield named failures when dropped, with the serial
test returning Ok(0) and the revision test trapping on the attempted
increment to 18446744073709551616. The first independent load sweep
reported 7 of 161 passing. The added cases check the last alias,
cancellation, interruption and premature release. See
AUDIT-RESPONSE.md and mutation-survivors.tsv for details.

The lead's ledger accepted 166 rows with the actual Update 3 audit
receipt and matching archived compiler. With the new pin the same
command, python3 ../oracle/ledger.py --groups --newlines, stopped at
the Delivery receipt before reaching History.

```text
AssertionError: ('delivery', '2f0700f0c59dbe568fb89bcc0548a577065dcede')
```

The lead subsequently updated the compiler list. A separate check verifies each
of the six History paths, source newline counts, K paths and uniqueness
across the port against GROUPS.tsv and the original Rust checkout.

My first reduced archive omitted the shared vendor directory and
raised `FileNotFoundError: ../vendor/game/data/text.lsrk`. Including
that tracked directory restored the clean group build. This check
used an empty cache and unset both RUST_TREE and EXACT3_BASE.
The subsequent benchmark confirmed the release Rust library retained
its hash with CARGO_PROFILE_RELEASE_LTO=false set explicitly. The
game workspace already used this profile behavior on Linux.


My first comparison of the two sweep logs asserted that every edit
had a unique row key. That assertion failed because kmutate records
the line without the column. For example, ten zeros in the same Sim
constructor have the same location and edit text. Counting repeated
rows with their result preserved all 1,505 trials across both runs.


## Shared provider check history

One Update 6 run ended during the mutation pass. A second reached
the final consistency guard after Core and Drift, but the shared
compiler executable changed during the run.

```text
assert hashlib.sha256(Path(laser).read_bytes()).hexdigest() == compiler_hash
AssertionError
```

The stable repeat used the archived compiler with its matching pin.
The new check used a scratch copy of the current executable.

The first clean-build archive was launched inside History and omitted
the enclosing directory. The shell returned `cd: .../history: No such
file or directory`. Running git archive from the repository root
restored the full Core subtree and the independent build passed.

The following probes failed while bringing up the new replay.

```text
[LSR0010] mixing operator precedence classes requires explicit parentheses
unknown K function `gc_saves_name`
expected a unique sibling file for payload.lsrk
error[E0080]: evaluation panicked: `Switch` holds only inline fields
error[E0308]: expected `()`, found `ViewReport`
FAIL test_gc_history_retry_capacity Trap(Bounds { detail: "arena.get(0) out of bounds (len=0)" })
```

Explicit parentheses fixed the rank comparison. The edge build now
includes the Saves plan and stages regular files for graph imports.
Switch derives Copy and the panic closures discard the ViewReport.
A one-byte arena cannot hold a box. The failed push leaves an empty
arena, which the refusal case now checks before reading any element.

The first sweep stopped with `Unexpected survivors Counter` after
9 argument, 16 retry and 8 resource mutations passed. New tests
exercise two shifted non-argument events, box tags and values,
stale tokens, exact pool capacity, premature reset, nonvacant
targets, staging reuse and rollback after an unchanged prefix.
The repeated sweep checks every remaining survivor against the TSV.

## Update 7 callback check history

The following intermediate checks failed during integration.

```text
LSR0109 expected constructor field player
LSR0203 duplicate native export base_scalar
duplicate symbol: laser_gd_put
LSR0202 unused import gd_describe
shared type GDReader conflicts with a declaration in data_shape.lsrk
LSR0102 unknown K function gc_game_register_new
error[E0463]: can't find crate for exact_game_core
AssertionError: 3-arm parity test edgefault.lsrk: 24/24 passed
Unexpected survivors Counter
error: wasm32 Lean certify gate failed (1693/2290 sites Lean-certified)
tests.gc_history_game_trace (function 356), declared on K line 5126: Lean cutpoint check failed. Function not proved. See loops on K lines 5164, 5173, 5182.
```

The event constructor now follows the provider's field order.
The test graph exposes the shared Game Data writer and reader once
and resolves the registration dependencies used only by tests.
The standalone rustc probe needed the dependency paths from Cargo's
artifact messages. The regular check obtains those paths from Cargo.

The first malformed Signed mutation slipped past the changed decoder
and was refused by the later frame size check. A direct sentinel test
now observes the decoder result. The first Pilot sweep left 22 argument
and 11 dispatch mutations. New tests exercise mismatched tags, unbound
input, malformed values, admission and capacity. The repeat matched
the 20 documented survivors across those two implementations.

The first Wasm replay failed certification after all 208 primary
three-arm comparisons passed. Separate helpers for the presentation
scan and checkpoint capture preserve the loop bodies. The updated
Wasm replay build passed with 1,734 of 2,292 sites approved.

## Second audit diagnostic history

The reviewer observed two host failures before completing the suites
with manual intervention. Neither machine-specific diagnostic was
reproduced on Linux. The updated SDK selection and stock comparison
logic passed simulated matching and mismatched host outcomes.

```text
unknown target arm64e.x1-macos
Bun 1.4.2 is older than the pinned Bun 1.4.5
```

These regressions were observed locally before the fixes or with the
reviewer's changes applied to the new checks.

```text
Pilot passed 208
FAIL test_gc_history_3 Return(Bool(false))
ValueError: sim.rs missing Counter({'gc_sim_confirm': 1}), unexpected Counter()
identity Err(OverflowTrap), Signed Err(OverflowTrap), PressLimit Err(OverflowTrap)
assertion left == right failed: paused false, n 1, b 18446744073709551615
  left: Some(18446744073709551615)
 right: Some(0)
LSR0002 expected binding name; found `out`
LSR1003 aliasing conflict on `buf`
Unexpected survivors Counter
```

Unequal ticks now expose the operand swap. An omitted confirm
substitution fails the pinned contract. The native length windows
and streamed formatting resolve the three binding failures. K returns
zero for the unpaused backlog after a checked overflow. The chunk
test uses a different variable name and a helper that ends the
exclusive loan before the read. The first types sweep exposed the
unused wide operand boundary, now checked in oracle/chunks.lsrk.
