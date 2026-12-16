# Windows audit response

The audit ran against 31a620780c. The pinned web sources, their tests,
and the shared plan definitions remain unchanged.

## F1. Admission at the node type boundary

[admission.rs](oracle/admission.rs) constructs nodes with the pinned
PlanBuilder and runs the original enabled and admit functions and the
linked reach adapter against the same Plan. The raw binding kind and
property ID both matter. The 105 rows in [admission.tsv](oracle/admission.tsv)
vary type 3, List (4), type 5, no handler, Press, Reachend, both handler
orders, neighboring IDs 36 and 38, Prop 37, Style 37 and both binding
orders. The successful result is represented by `Ok(())`. Errors retain
the original message. Rows 16 and 51 (zero based) isolate the List
versus non-list decision. Each refusal also runs with a draft one byte
too small.

## F2. Sensitivity of replay

`./check.sh replay` consumes the plan vectors directly. Each accepted
margin also runs with one output slot. The replay checks start-only
idempotence, uniform conversion and a positive second edge with a zero
first edge. [audit_mutations.py](oracle/audit_mutations.py) gives each
of the eleven changes its own renamed implementation and calls it from
copies of those same replay tests. It checks for a complete test report,
fuel remaining and a failing witness for every change. The witnesses
are in `rung2.audit_faults`. M10 makes the short draft trap. All other
reviewer changes give a wrong answer.

## F3. Sweep inputs and measured counts

`bash oracle/mutate.sh FILE.lsrk` runs up to 40 faults with two workers.
It builds [pilot.rs](oracle/pilot.rs) once with the checkout's Laser
libraries. For each copy [probe.py](oracle/probe.py) joins the copied
K and selects whole declarations reachable from the file's fixed tests.
The fast probe starts with boundary tests and a representative for each
new declaration used. The second probe runs every relevant fixed test.
Both run the Pilot arm, stop on the first difference and must pass on
unmutated K. The ordinary replay runs all three engines. Each sweep
records refusals during compilation separately from execution failures.
An unexpected runner exit invalidates the sweep.

The archive includes the implementation hash, the full and quick
replay source hashes (including transitive K), the command scripts,
shared K, vendored files, compiler sources and K_PIN. Verification
regenerates the fingerprints. The pin histogram and per-file counts
come from the verified rows. [compare.rs](oracle/compare.rs) counts
completed comparisons and short drafts in their loops. The transition
and text generators also report their own trial counts.

The verified archive has 984 rows for 25 files on 3214567e. Of 964
refusals, 30 fail compilation and 934 fail execution. All 20 survivors
are listed in [mutation-survivors.tsv](mutation-survivors.tsv). The
two small files bytes and cold had only 35 and 29 eligible changes.
An earlier cyclic guard walk exhausted the interpreter during a
mutation run. The implementation now uses a bounded walk. The archive
excludes interrupted sweeps and the earlier fuel failures.

## F4. Dispatch and independent controls

The overlay records margin default, parse, start_only, uniform, nonzero,
chunk parsing and reach enabled and admit. [gate.py](oracle/gate.py)
requires margin_parse and reach_admit in the stock web trace. A separate
linked [libtest](oracle/reach_dispatch.rs) must reach all four audited
methods and exercise both admit outcomes. Selection calls three of these
methods internally in K, bypassing their Rust adapter entry points in
the stock tests. The gate checks each required call with its name
removed. The plan driver also requires default, chunk parsing and
enabled. [reach_faults.py](oracle/reach_faults.py) substitutes the pinned
Rust body of each of eight adapter entries in turn. Each run must keep
the plan results and lose precisely the substituted dispatch. The
separate binding controls return early from one exported function at a
time. The non-list Reachend case fails an unconditional success return.

## F5. Stock failures and full-check status

The comparison retains the raw Cargo exit and test names for each
suite. The lead's stock web and routes failures are supplemented by
local unlinked stock controls, including the browser parser, painted
pixels and the ignored keyed-stack publisher. A changed name, missing
summary, unsuccessful build, incomplete target batch, missing call or
changed publication fails the gate. Negative controls cover an equal
count with a different failure, missing output and unexpected success.
Baseline parity leaves the actual suite failures visible. It does not
establish rung 3.

## Long fields and template ownership

A 2^32-byte field reproduced the old OverflowTrap. The adapter now
borrows 64 KiB chunks for large fields. The K state tracks token phase,
unit, both signed lengths, exponent, decimal position and the discarded
tail used for rounding. [compare.rs](oracle/compare.rs) checks the
contiguous and chunked paths against Rust on the same grammar inputs,
including split suffixes, arbitrary bytes and long decimals. The plan
driver verifies a real 2^32-byte invalid field and an accepted field
split inside its unit. Static reach.js fragments stay committed in K.
The oracle copies the pinned JS only for the Rust include_str! call.

## Further work on partial rows

Window row depth and lazy key captures now call web_window_scope. It
uses the active group's web_active_walk on shared derive and resource
ranges. The generated comparison checks the original visit and access
functions, including cyclic references, at one million roots. Form
requires a TextInput with Submit. Drawing and world admission require
Canvas. Neither node type is recyclable. The adapter no longer queries
those three Rust predicates for any node. See [coverage.csv](coverage.csv)
for remaining provider work.

The adapter also asks web_window_page_source whether to check a
resource, a derive or a projection. The sources group's vendored
plan_code_project handles the latter two. [page_peer.rs](oracle/page_peer.rs)
constructs pinned PlanBuilder resources and derives. It compares
one million subjects, including altered and truncated instructions,
against the pinned page_view. The resources group's K shell traversal
runs over the same shared view. [lazy_dispatch.rs](oracle/lazy_dispatch.rs)
compares every node of four compiled fixture plans with the original
navigation_shell, requiring positive and negative results. The
supplemental suite requires both the reach calls and navigation_shell.
The stock web subset separately requires page_source. The Rust host
still supplies route, baked and component membership facts and
orders the two cache requests. This row remains partial.
