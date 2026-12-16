# Controls audit response

The independent audit confirmed both complete production rows at rung 2.
It reported no wrong answer or surviving behavior change. All eleven
independent mutations and the discarded-answer adapter fault were
refused. The production K and adapter bodies are unchanged. The four
Rust test rows remain replays. No partial or untouched row remains in
[the group table](coverage.csv).

## F1. Duplicate parent rows

The merged lead checker selects controls/coverage.csv. I corrected
the K paths there to be relative to controls/ as the aggregate reader
requires. The group check now validates each referenced K file, the
selected table and the six assignments. It records stale parent paths
in `inventory.duplicate_parent_rows` so the issue remains visible.

The lane may edit only controls/. The lead still owns the six obsolete
rows in apple/tool/coverage.csv. [NOTES.md](NOTES.md) requests their
removal with [a ready patch](retire-parent-rows.patch) that retains the
header used by combined.aggregate. I applied it in an isolated checkout.
The lead's inventory and aggregate checks covered 274 distinct files
and 117,666 lines. Each controls path appeared in exactly one coverage
table and one aggregate row, with all K paths present. Until the lead
applies the patch, reading every CSV directly can still double count.

## F2. macOS-only Rust targets

The full gate reads target_os from rustc and verifies the original
file guards. The S2 Rust reference, S2 Swift compilations and date-picker
Rust suite have explicit skip records on non-macOS targets. The S2
portable tests, archive and mutation checks still run. The script
continues through gestures, directed faults, the production sweep,
discarded-answer checks, platform checks and integration. A selected
Rust test that runs zero cases still fails the gate.

[Regression tests](oracle/test_gate.py) check the macOS and Linux paths
using rustc target configurations. They forbid the macOS-only calls on
the Linux path and require the portable S2 stages. The local host is a
Mac. This is a routing test, with no claim of a native Linux full run.
A clean staged checkout with RUST_TREE and LANE_ROOT unset also passed
all 483 K checks per engine using `check.sh build`.

## F3. Mutation evidence

[mutations.json](mutations.json) was regenerated with the checked-in
launcher, one job and a maximum of 40 faults per file. The cache covers
mutations.py itself, the declared order, replay code, both fixture sets,
the toolchain, the runner and the joined dependencies. A matching key
with more than 40 attempts is refused too. In scratch I changed each
of the launcher, order, Wasm runner, shared fields, group fixtures and
vector generator separately and confirmed all invalidated the cache.
I also confirmed a 60-row cache was refused.

The Wasm fast stage uses the same committed hook and typed plan tests
as the full gate. It refused 11 of 12 append faults, 40 of 40 gesture
faults, 11 of 11 control faults and 5 of 5 plan faults. The only
survivor passed all three native arms. Enlarging the cursor from two
words to three cannot change what the two-word cursor code reads or
publishes. See [the equivalence record](mutation-survivors.tsv).
Unchanged directed and test-driver results retain their original pins.
The variable-needle photo comparison retains its length guard, a
same-length byte mismatch trace and the directed asset fault.

## F4. Same-host library comparison

[Integration](oracle/integration.py) runs the full stock library before
installing the adapter and the full joined library afterward. Both runs
exclude only the test that signals PID 1. Both must have one complete
outer libtest summary and consistent result counts. The gate compares
the exact command, failure names and counts, and the Swift diagnostic
when the ratchet fails. It uses the outer failure list so a nested
Cargo test cannot add a spurious failure. No host failure is whitelisted.

The comparison regressions accept the same three host failures in
another order, reject a changed name at constant count, and reject
empty, incomplete, differently filtered or inconsistent results.
See [the report](REPORT.md) and [evidence](evidence.json) for the
actual host comparison and dependent test totals.

## Shared dependencies

The group keeps no private base copy. The gate compared the shared
files byte for byte with the latest numbered snapshot, 007. The stale
base inventory listed no apple/tool copy. No float interface or new
Rust-owned production data was introduced.
