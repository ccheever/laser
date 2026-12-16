# Forma conversion audit response

The independent audit at 549c1a092f confirmed four partial sources,
two replayed generation fixtures and two untouched fixtures. The ledger
keeps those rungs. The new comparison uses Exact3 fa6a2bcc and Laser
3214567e (Update 7). See REPORT.md for run totals and BLOCKERS.md for
the remaining providers and ABI limits.

## F1. One-byte stems

The new capture in oracle/export.rs creates a.json, ab.json, .json and
x.JSON successively with the same modification time. After each insert
the unchanged Rust kept_files supplies the ordered IDs. The second
case is the auditor's pair. The four answers are in oracle/export.txt.
The predicate compares a timestamp plus filename with 17 bytes. A bare
suffix is excluded and one byte before it suffices. The existing K
answer was correct. Raising the threshold to 18 now fails all four
new cases, with 191 of 195 export vectors passing on that mutant.
Run `./check.sh stems` or the full check. The check requires a named
kept failure and the normal replay checks both capacity and order.

A further seed-1 sample found an accepted change to timestamp span
validation. oracle/misuse.lsrk now checks reversed ends and the
12-byte bound. See oracle/audit/stems-first.tsv and stems-repeat.tsv.
The new app and CSS modules have separate samples. The two equivalent
CSS changes are explained in mutation-survivors.tsv. Unchanged files
retain their historical samples and pins in research.md. M1–M3, M5
and M6 were refused in the audit. No result is attributed to M7–M10.

## F2. Snapshot freshness and reproducibility

Refreshed the six direct and seven nested base files at snapshot 007
and updated vendor/base/SNAPSHOT. The check prints every matching
snapshot per file, requires the newest bytes and reports a stale label
separately when a new publication is byte-identical. All 13 match 007.
In scratch the old label with unchanged bytes passed this check. Adding
a newline separately to direct text.lsrk, nested fields.lsrk and
the sibling copy of typescript.lsrk failed the corresponding check.
A clean replay pointed at an absent Rust directory passed 950/950.
No local label edit or
generation from Rust is needed for K replay. Dependencies come from
the checkout and the compiler, Rust tree and build paths come from
the environment. See README.md for the commands.

## F3. Distinguish a regression from an existing failure

`./check.sh check` runs the same unmodified contract and exact-agent-mcp
tests before and after the adapter. oracle/parity.py lists the actual
it executable after each run and reruns only missing tests with exact
filters. It isolates stack_depth cases, records signals separately
and never counts an abort as a pass. The evidence preserves Cargo
exits and initial counts, recovery commands, outcomes, package and
target-qualified failure lists, ignored names and inventory hashes.

The differential gate requires matching inventories, no new failing
test or target, no new abort or changed ignored case, and passing
conversion and dependent groups. A missing result or failed capture
also stops the run. oracle/gate_test.py tests the matching red control
and rejects changed outcomes. `./check.sh strict` also requires both
original Cargo exits to be zero. The integrated gate remains red.
On cdbfdd50b0 the full clean run exited 0 with zero differential
regressions. Both suites passed 2,294, failed 116 and ignored two.
The remaining case aborted on both sides. All 25 control assertions
passed and all 25 selective bypasses failed by name.

## F4. Sibling emitter

Refreshed vendor/emit, including the seven changed K files, its index,
the Plan view and the vector generator. The isolated build uses the
sibling join order. `./check.sh types` replays the two type generation
cases and requires both to fail on bypass. Both original answers still
match. The full check compares the captures and the Rust generation
golden against the pin.

## Ownership since the audit

Generation now uses the lead's parameter table and makes both package
fallback decisions in K. The CSS path stages the overlay, chooses the
producer, completes the call, publishes diagnostics and updates the
retry set in K. The host retains app loading, evaluation, compilation,
diagnostic location conversion, filesystem calls and command effects.
Two diagnostic mutants omit an operation and change its ID separately.
Neither the incomplete providers nor the inferred large-packet and
name limits qualify for full parity. No shipping Rust was changed.

## Second audit at 31a620780c

The reviewer confirmed the eight rows as claimed. Four production
files remain partial, two generation fixtures are replayed, and the
icon and motion fixtures still run outside the conversion path.

### F1 and the text tie-break

The replay includes oracle/cases/sort.lsrk. A single pair is accepted
with missing 0 or 1. A non-boolean flag, including 2 with fields a, x,
b, y, must return -2. Two pairs with flag 1 must also fail. Reversing
the text order of pairs with identical names tests both heap orders.
The new tests refused M2 and M6 by name in check.sh guards. This
covers the secondary key before the generated walk comparisons.

### F2 and the read budget

oracle/cases/export.lsrk pins the exact budget, one and two bytes past
it, a difference of 2^63 and one greater, u64::MAX and the left bound
on both sides of i64::MAX. Dropping the rejection and wrapping the
subtraction failed test_cli_fe_charge_overrun. The production read
loop uses take(left + 1). The wider tests exercise the public K entry.

### F3 and integration

The reviewer did not finish the adapted Cargo comparison or the
per-binding controls. The adapter now has three additional bindings
for wide fields, sorting and pruning. A direct run passed 28 controls
and failed all 28 individual bypasses. The routing test discovers the
binding set from the installed adapter. The comparison checks named
failures, inventory, ignored tests and recovery. Only strict also
requires clean suite exits. Neither result raises a row to rung 3
when there are stock failures.

### Width limits and ownership

The adapter previously passed the complete text and accumulated
directory packet through u32. At 2^32 bytes the former cannot enter
the generated binding. At 2^32 aggregate bytes the old walk cannot
publish the field ends, and the export packet could panic on conversion.
The audit inferred these cases without allocating such a file.

The walk now lends large texts in 64 KiB scalar-aligned windows, keeps
the original storage by the K row index, and restores it before ordering.
K compares equal names by text even when the first different byte lies
after several windows. The command path can have 10,000 files, each
contributing at most 64 KiB plus its bounded OS name and two offsets to
the walk slab. The CLI plan path also uses windows for large sources.
The baseline path filters and orders packets of at most 4,096 entries
and performs global descending ordering and pin-aware retention in K.
Output growth stops at u32::MAX instead of requesting 2^32. The
unchanged small-packet ABI is exercised separately. The unrelated
writer and JSON packet limits are still recorded in BLOCKERS.md.

The CSS and selector helpers are private definitions in two module
scopes. The lead's stage_sources.py extracts both bodies from css.lsrk.
There is one authoring source. Keeping the private definitions in those
scopes follows the published join and introduces no second native export.
The snapshot check compares all vendored base bytes with the newest
snapshot. STALE-BASE.tsv listed no path for this group.


### Why the two original stock totals differ

| Run | Reported host | Passed | Failed | Ignored | compile_cost |
|---|---|---:|---:|---:|---|
| Lane d4ca98c7f4 | macOS 27.2.1 arm64 | 2,294 | 116 | 2 | failed |
| Independent audit 31a620780c | shared Darwin arm64 | 2,295 | 115 | 2 | passed |

Both ran the unmodified Rust package. The reviewer reported no other
difference and did not report a machine ID or successful counter value.
The host descriptions do not establish distinct physical hardware.
tests/compile_cost.rs checks the minimum process instruction count
across five warm compile_path calls against a per-program ceiling.
It separately requires the doubled-work control to fail. The lane
measured 33,872,010 for notes against 33,762,858, an excess of 109,152.
The audit pass means its ordinary run stayed within the ceiling.
This is an instruction count, not a wall-time limit. The evidence
cannot attribute the difference to machine load or a particular CPU.
The check now records three independent invocations of that same
binary with --nocapture. These diagnostics do not change suite results.

### Supplemental mutations and reproducibility

All three sampled files used seed 1, --fast, --max 40 and --jobs 2.
The initial counts include compiler refusals. No mutant timed out.

| File | Initial refusals | Additional test refusals | Equivalent |
|---|---:|---:|---:|
| sort.lsrk | 36 | 0 | 4 |
| export.lsrk | 37 | 3 | 0 |
| parts.lsrk | 38 | 1 | 1 |

The second checkout at 6d75a74846 exercised the survivors directly.
An empty 12-byte directory table must succeed. Short headers and a
nonzero count without its offset table must fail. The resulting
directory_header case rejected the three changes at lines 81 and 83.
A five-row merge must advance to a full second pair before its unpaired
tail. second_pair rejected the change that always clamped the second
cursor to the end. All twelve guard cases passed unchanged. Each of ten
individual changes then failed its named case. The replay with no Rust
tree passed 1,029/1,029. The five equivalent changes have individual
reasons in mutation-survivors.tsv. No other source file was resampled.

The three a2-*.tsv files under oracle/audit preserve the initial runs.
a2-guards.json records the targeted reruns. current.json hashes the
compiler pin, sampled programs, final programs, tests, vectors, runner
scripts, staged modules, vendor files, receipts and explanations.
The three sampled programs also matched those in the clean comparison
checkout at 6a88df40d0. The guard additions at 6d75a74846 changed no
implementation. Run ./check.sh receipts for the manifest alone.

The fresh lane control at 6a88df40d0 gave 2,294/116/2 on macOS
27.2.1 arm64 with a notes minimum of 33,894,696. Three diagnostic
runs of that exact stock executable, without rebuilding, produced
minima of 34,512,729 (failed), 33,446,384 (passed) and 33,723,135
(passed). The same process-level measurement crosses the fixed
33,762,858 threshold on one host. This reproduces both outcomes
without changing the port or the fixture. Full samples and commands
are under cost_probe in evidence.json.

### Final comparison for F3

The clean run at 6a88df40d0 finished both Cargo suites and routing.
Both returned 101 with 2,294 passes, 116 failures, two ignored tests
and the same stack_depth::deep_whens_fit_a_small_stack abort. Recovery
covered the same 516 other missing results on both sides. The inventory
hashes, failed tests by target and ignored sets matched. Both dependent
runs passed 19/19. The adapted initial notes minimum was 34,235,598.
The selective controls matched 28/28 at exit 0 and the early returns
matched 28/28 expected failures at exit 101. The differential command
exited 0. The integrated result remains false. All six Rust captures
matched. This resolves the reviewer's missing observation without
claiming that the unmodified suite is green.
