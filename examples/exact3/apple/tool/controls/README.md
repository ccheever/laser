# Apple tool controls

The integration branch already supplies the four K files in [order](order).
This group follows the hook ABI in [PLAN](../PLAN.md). The original tests
remain Rust. See [coverage](coverage.csv) for the six assigned paths.

| Rust item | K counterpart | Ownership |
| --- | --- | --- |
| SwiftHooks::emit_textarea_type | at_emit_textarea_type | The caller lends growing_textarea. K selects the class and appends the entire declaration. |
| SwiftHooks::emit_control_hooks | at_emit_control_hooks | K uses select_control, captured_shown, canvas_field_events and date_picker in order to choose the delivery path and append optional declarations. |
| GESTURE_BRIDGE_C_HEADER | AT_GESTURE_BRIDGE_C_HEADER via at_gesture_bridge_c_header | K owns the immutable bytes. The adapter may materialize this Rust constant at build time. |
| is_gesture_commit | at_is_gesture_commit | K classifies the Format 7 event byte. No retained state. |
| plan_uses_gesture_commits | at_plan_uses_gesture_commits and at_plan_table_uses_gesture_commits | The producer lends event bytes or a validated handler table and storage. K scans until the first match. |
| emit_pan | at_emit_pan | K selects the layout branch and writes the complete Swift function. |

The build job owns the destination and lifetime. Each writer takes start
and a mutable byte window. K checks the entire fragment before the first
write and returns the new end as i64. A negative end requests that total
capacity without changing any byte. Empty output at zero succeeds. Only
constant ASCII fragments enter the writer. The adapter provides Rust
String storage, projects typed plan events and releases its loans on return.
The selection of input flags, compilation of apps, and UIKit execution
belong to other owners.

## Measurement plan

Use the lead's event-predicate workload. Check the accepted count over
10,000 passes through EventKind::ALL per sample. Discard three warm-ups,
alternate Rust and K order for 21 pairs, compare median paired change
and quartiles, and keep the repeat Rust arm and host allocation counts.
Include the generated binding cost. This measures a single operation.

## Run

Use the pinned environment with LASER, LASER_LEAN_CHECK, K_PIN,
LASER_CACHE_DIR and CARGO_TARGET_DIR. The full run uses EXACT3_PIN,
RUSTUP_TOOLCHAIN and RUST_TREE pointing to the pinned Exact3 checkout.
Run these commands from this directory.

* `./check.sh build` builds the native library and replays committed
  vectors in native optimized, native sanitizer, Pilot and Wasm. This
  path needs no Rust checkout.
* `./check.sh` also refreshes the Rust answers in scratch, compares
  them with the checked-in vectors, checks mutations and adapters,
  and runs integration. Read [evidence.json](evidence.json) for the
  actual commands, pins, outcomes and any baseline failures.
* `./check.sh bench` prints the paired samples and updates
  [benchmark.json](benchmark.json) and [pairs.csv](oracle/pairs.csv).

The build follows [order](order). Every product goes under
CARGO_TARGET_DIR/controls-standalone. The lead supplies the frozen
types, vendor tree, Rust example, replay generator and runtime bridge.
The group adds fixtures and tests in [oracle](oracle). The automatic
sweep reuses [mutations.json](mutations.json) only when the compiler,
checker and all sweep inputs match, including the dispatcher, source
order, vector generator and Wasm runner. Each file gets at most 40
faults and one job. The fast stage compiles the same committed replay
to Wasm. Any surviving fault runs on all three native test arms.
The nine directed hook faults have a separate cache in oracle/hook_seeds.json. Its key
covers the compiled inputs, imports, toolchain and test runner. Every
full check still tests for a missing or discarded K answer at all six
production adapter entries.

### What the counts cover

The 245 rows cover all 92 event kinds, 132 event lists, and 21 complete
outputs. The table checks run the same lists against lent and materialized
plan rows. The 246th hook test targets capacity refusal. The generated
event and handler comparisons run separately on native. The original
Rust asserts still run in the hook filter. The joined pan filter also
replaces selection with the K owner. Both filters overlap the library
run. Do not add those totals.

The standalone Rust adapter is [the lead adapter](../oracle/adapter).
Its five Rust files total 69 lines, including build and constant emission.
The shared Rust oracle has 169 lines for reference, app inputs and
generated comparisons, plus 69 for the benchmark. Local Rust scaffolding
adds 44 lines for gesture fixtures, 18 for platform output and 42 for
the negative adapter probe. The S2 and gesture harnesses add 341 and
265 Rust lines. Local Python orchestration and regression tests total 1,167 lines. The two
test-only K drivers and their boundary tests total 461 lines.
These counts exclude generated bindings. None of this scaffolding
counts toward ported Rust lines.

### Integration limits

The full gate runs the stock and joined tool library suites on the
same host. Each excludes the test that calls terminate(1). Both runs
must report one complete suite, matching commands, totals, exit status
and identical failure names. When the Swift source ratchet fails, its
diagnostic must match byte for byte. An empty or aborted suite fails.
All other selected checks must pass. See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
for the platform checks and the coverage handoff.

The S2 and date-picker Rust suites declare a macOS target guard.
The gate checks the guard in each original file and reads target_os
from rustc. On other targets it records both suite names and skip
reasons. The portable S2 replay and archive still run. The SDK builds
need macOS. No live UIKit or XCTest result is claimed on either host.

To run the target and comparison regression tests from this directory,
set RUST_TREE as above and use a disposable output directory.

```sh
cd ..
export AT_WORK="${CARGO_TARGET_DIR:?}/controls-regressions"
mkdir -p "$AT_WORK"
python3 -B controls/oracle/test_gate.py -v
```

### S2 harness replay

The test-only driver in [oracle/s2.lsrk](oracle/s2.lsrk) borrows the
unchanged private token reader, comparison and ordered key traversal
from devices. The K driver assembles the six Swift files, edits only
the first IME and readonly anchors and builds all five argument lists.
The job retains the lease decision, device byte length, stage and failure
state. The SDK response and UDID have caller-owned backing storage.
K distinguishes borrowing, booting, losing a boot race, a failed
bootstatus launch and a nonzero bootstatus exit. A failed spawn still
runs owned shutdown. The terminal status distinguishes assertion
failure from successful compile-only fallback.

The Rust reference runs the original test body in scratch with its
Command import bound to a script. The script uses real file reads,
writes and tempdirs. It records argument boundaries, the source bytes
at the compiler call and every scripted response, including errors.
The [committed fixture](oracle/s2.json) interns repeated command events
and normalizes only the temporary directory. The gate compares all
cases in order, recompiles the five captured variants on macOS and
checks generated inputs against the generated native bindings.
Only Swift compilation uses xcrun. No simctl action is executed.
The K driver, test functions and fixtures are outside production order.

The test driver survey uses eight sampled kmutate sites plus directed
faults. Its cache binds the compiler, checker, joined K, generated tests,
base and runner. Delete oracle/s2_survey.json to repeat the sweep.

### Gesture harness replay

[oracle/gesture.lsrk](oracle/gesture.lsrk) uses AtOptions, AtProduct,
AtSimulator and AtSpan from the lead. K orders the file requests,
formats the PID, builds two app variants and two core apps, and lends
the original image to the write request. It checks the bytes read from
the spring-links bundle. Four shared product records stay in a K array
until the job ends. A successful acquisition supplies the simulator ID
handle. K selects each product for installation and builds the entire
xcodebuild argument list. The eight-job option is only request data.

After acquisition, the first install or command error takes precedence
over a deletion error. Failure to remove the scratch directory is
ignored as in Rust. The check separately observes read panics and image
mismatches. The host clock and elapsed-time formatting stay in Rust.
The K filter accepts the String returned by run and preserves Rust line
break behavior. Its UTF-8 entry also has malformed byte checks.

In scratch the Rust test body uses scripted file, build and simulator
imports. A local print macro captures selected lines. The process ID
is normalized to 419. [The fixture](oracle/gesture.json) supplies
the original image, report, ordered requests, failure handles and
outcomes. No real device or Xcode test is started. Delete
oracle/gesture_survey.json to repeat its sampled and directed faults.
