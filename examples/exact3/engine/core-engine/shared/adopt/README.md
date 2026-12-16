# Engine provider imports

Run these commands at the core-engine root with the usual check environment.
Use a fresh destination below the build scratch directory for each module.

```sh
python3 -B oracle/adopt.py stage plan "$TMPDIR/plan-reader"
python3 -B oracle/adopt.py plan
python3 -B oracle/adopt.py
```

The first command stages the actual K siblings with an executable consumer
as the root. Replace the test root in your scratch directory with your
group's reader. The second runs the plan example. The last checks all
six imports on optimized native, ASan/UBSan, Pilot and freestanding Wasm,
and builds both release targets with Lean. The combined check also runs
these imports. The two public evaluator self-tests are additional Wasm
exports. Every exported test must pass and the names must match.

| Stage | Owner files under vendor | Consumer entry points |
| --- | --- | --- |
| plan | plan/shared | [Frames, value retain and release, lists, bytes, bindings, code and literals](plan_test.lsrk) |
| scope | engine/core-eval/shared | [Resume LoadSlot on the borrowed scope, record the operand and propagate the trap](scope_test.lsrk) |
| style | kernel/style/api.lsrk | [Apply graph batches before publishing the builder, query nodes and roots, retain masks and record missing token reads](style_test.lsrk) |
| session | engine/core-plan/types.lsrk, shared and session/image.lsrk | [Admission, ordered root settings, mounted region and data read cursor](session_test.lsrk) |
| clocks | engine/core-plan/types.lsrk and clocks | [Context chunks and staged stream](clocks_test.lsrk) |
| computed | engine/core/shared/style.lsrk | [Computed box and painted border reads](computed_test.lsrk) |

Keep the sibling graphs separate. Several owners publish their own
types.lsrk or records.lsrk. The clocks source uses the owner's join order.
The two image bodies share one declaration import. The generated kernel
bundle includes the property snapshot implementation. Do not import
props.lsrk again in that graph. See research.md for the generator input.

The frame holds a one-based reference to the consumer's PlanValue table.
Retain payloads for all pending readers, then release on replacement,
refusal or retirement. Code and literal ranges borrow the plan bytes.
A tree batch owns its staging buffers. Discard failed staging and keep
the old snapshot. Before installing a successful batch with payloads,
consume every returned action in order. The graph example creates a
node and a root and has no property payload to resolve. The typed
patch, session and retirement requests remain in NEEDS.md.

sources.json pins every external input. The stage also copies the
current engine reader from shared. The evidence records the exact
staged bytes including the consumer. These checks cover the provider
interfaces. Each group still needs its own Rust comparison to raise
its rows in coverage.csv.
