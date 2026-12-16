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
