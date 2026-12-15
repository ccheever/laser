# Audit follow-up for contract/lower/params

The second review at 49a000de2 confirmed all five partial coverage rows
and the earlier fixes. It found two unguarded behaviours and one cost
problem. The following work addresses G1 through G3. Rungs stay at
the levels supported by the passing suites.

## G1. Largest finite step

Commit bdd9ffc64 adds number and decimal-string cases for the greatest
finite binary64, its immediate predecessor and overflow to infinity.
Both finite values are accepted. Rust supplies the exact rejection for
infinity. The generated driver checks both parameter representations.
Rebuilding against A5 failed on the numeric maximum with an extra
forma-param-step error. Replay seed 40 failed test_cl_params_declared_0
on all three engines.

## G2. First declaration of a shared token

The same commit tests a#C.x and b#C.y with tokens t/t and t/u, with
no additional identities. The Rust oracle checks both public resolvers
by reference identity. The replay checks both K paths by ordinal. For
the second full name, the shared case selects p0 and the distinct case
selects p1. The generated driver now checks them inside the main gate.
The A8 library selected p1 for the shared case and failed the comparison.
Replay seed 41 failed test_cl_params_resolve_0 on all three engines.

## G3. Index a one-shot diagnostic

Commit 923f74027 changes cl_params_shown to take two borrowed u32
workspaces. When a message contains two or more markers it builds
the existing Shown index once per call. A single marker still uses
one table scan. No path scans all declarations for every marker.
Rust packs the table, supplies scratch and retries short output.
The K tests check both scratch bounds, the single-marker path,
adjacent markers, malformed rows, longest matches and short tokens.
Seed 42 reversed the choice of path and failed both workspace and
vector cases. Index cost depends on distinct token lengths, output
retries and hash collisions.

The paired bench checked every output byte including messages with
154, 1,539 and 7,693 markers. At 2,000, 20,000 and 100,000 names the
first rerun measured 0.85, 10.35 and 67.29 ms in K against 0.25,
2.72 and 21.21 ms in Rust. Packing, allocation and retries are timed.
The audit measured 144.6 seconds on the previous largest K case on a
different run. Times vary across machines and loads.

## Audit checkpoint

The clean clone at 923f74027 on 9d7587d8 passed 586 Rust vectors,
117 native and Wasm tests, 43 targeted faults, 49 removals, 46 ABI
bypasses and 45 groups of one million comparisons. The unchanged
suites passed 205 with 3 ignored and 25 with none ignored. The extra
contract CLI again failed on the same six targets as the matched Rust
control, with no differing reported outcomes. Its Notes measurement
was 34,033,660 instructions. A stack abort makes the counts incomplete.
A later check covers the additional collision test from 1c8486728 and
the subsequent ports. See REPORT.md for the current evidence.

The reviewer also tried keeping a K call and discarding its output.
The ordinary receipts alone cannot distinguish that from correct use.
The generated check now changes a returned token byte after the real
call. It requires this change to reach the comparison. I repeated F-B
in a scratch adapter that returned Rust's answer after calling K. The
ordinary control passed and the negative control stopped with
“Adapter ignored the altered token name”. This experiment is specific
to token_name. The inventory rejects 54 single-site removals and the
runtime checks reject 51 successful early returns.

After the review I moved column substitution, shadow splitting and
reply formatting, expanded reads, fallback names and motion helper
literals into K. The 18-file mutation sample has 693 refusals, 16
timeouts and 11 equivalent survivors. Each survivor has a reason in
mutation-survivors.tsv. See research.md for the initial failures and
REPORT.md for the current checks and remaining Rust work.

No params path is listed
in STALE-BASE.tsv. All 18 shared base sources match snapshot 006
and all six private numeric sources match the shared package.

# First review at f871cbfb9 (historical)

The audit examined f871cbfb9. All five source rows remain partial.
The claims here cover only the operations named in coverage.csv.
The checked design, syntax walk, kernel evaluator and publication
dependencies are still open in BLOCKERS.md.

## F1, F2 and F3 — wrong answers

Commit cf6b39770 saved the Rust answers before changing K. Replay
reported 92/95. Isolating the first, second and sixth resolver cases
also failed all three independently. Each failed on optimized native,
ASan/UBSan and Pilot. Commit cb613c700 corrected the K and wire format.

* F1. For a#foo with query foo, the full and short indices retain the
  declaration. The sharing table skips the missing identity. Both
  scalar and indexed lookup now yield forma-param-ambiguous and the
  empty list in the diagnostic. Forma uses an empty sharing key for
  a dotless query. Lowering uses the query itself in the diagnostic.
  The vectors include a named component and a real empty identity to
  distinguish these rules.
* F2. The resolver reserves a second length of CL_NONE for a standalone
  component. Zero denotes an actual empty token. The public adapters
  and both K resolvers now preserve a#Card.r with the empty token,
  including its first declaration ordinal. This changes the encoding
  of standalone identities. NOTES.md gives the new packing rule.
* F3. The six-byte param. marker controls where a scan starts. A match
  may consume fewer bytes. The scalar and indexed paths replace pa in
  param.foo with a#C.x to produce a#C.xram.foo. The vectors also cover
  widths one through seven, a miss, repeated markers and Unicode text.

The oracle checks both public Rust resolvers for each new resolver
case. The K replay compares status, ordinal, diagnostic bytes and
names_a_param. The generated driver includes the three audit examples
as control witnesses in addition to the seeded grammar. A separate
run of oracle/mixed.py matched all 840,000 resolver queries against
Rust, checking declaration identity, errors and names_a_param. It
also compared both displays for tables without an empty token.

## F4 — skipped K

The expected sites in oracle/adapter/required.tsv are committed
independently of the source under test. Each row identifies an
adapter file and binding, with repeated sites counted separately.
The check requires exact agreement with the generated K interface
after excluding only the scalar K resolver. The indexed resolver is
the one wired to Rust. Each generated comparison run requires a
receipt after a successful native return for every adapter binding.
The integration checker requires the named receipts for each passing
suite, including owner grouping and source classification in both.
The broader generated run covers exports beyond the paths the Rust
suites happen to visit.

The negative controls remove each of 49 call sites separately and
force an early success from each of 46 generated wrappers. The latter
must cause an assertion failure after the selected bypass was hit.
For a separate test I replaced token_name in a scratch adapter with
the audit's FNV-1a Rust answer. The inventory rejected the missing
names.rs call. Building that adapter directly with the already
instrumented ABI independently produced this runtime failure.

```
thread 'main' panicked at generated.rs:490:9:
missing K receipt for cl_params_token_name
```

## F5 — mutation survivors

The committed replay covers 19, 20, 21 and 22 eligible names, the
priority values 3 and 4, and the adjacent cases xvar(--ink) and
a space followed by var(--ink). The refusal strings are harvested
from the private Rust function with a controlled colour vocabulary.
The generated declaration stream includes priority 4. The three
audit changes M3, M5 and M10 are now explicit seeds in check.sh.
They run against the committed K replay independently of the CLI.
I also rebuilt the generated driver against a scratch library with
M5 applied. Allowing 4 removed the expected forma-param-priority
error and triggered the error list assertion in generated.rs:709.

## F6 — variable needles

The audit confirmed correct results at the earlier pin. The bounded
slice comparisons remain. The replay now checks prefix, offset,
suffix, different last bytes and zero-length needles in addition to
the indexed diagnostic check. These run on all native engines and
Wasm. No compiler workaround or alternate host path is used.

## Scaling and reproducibility

Commit 0409e0e15 indexes collisions, duplicate entries and reachable
defaults. K stores the first file per hash and emits refusals in
declaration order. Expanded scratch holds declaration offsets and
seen flags or a work queue of reached defaults. Small buffers retain
the compact scan. The two paths are checked against the same vectors.
The benchmark checks ordinals and every link in chains of 1,000 and
2,000 declarations. See baseline.txt for raw timings. These measurements
are machine-specific and the indexed paths can still degrade under
adversarial hash distributions.

No params path appears in STALE-BASE.tsv. The shared foundation's
18 files match published snapshot 006, and all six private num files
match the shared package. Both comparisons run inside the check.
The lead removed the duplicate coverage rows. The check uses the
environment and committed K sources, without a lane directory lookup.

### Further mutations

The final kmutate runs on 9d7587d8 sampled 40 faults with seed 1245
in each of 16 implementation files. Each copy used its own K source
and committed replay. The results were 615 refusals, 14 timeouts at
15 seconds and 11 equivalent survivors. The tool returned nonzero.
See oracle/kmutate.tsv for the sample, mutation-survivors.tsv for a
reason per survivor and research.md for boundary cases added on retry.
In particular the malformed column test now provides enough space
for a valid pair. Otherwise an unrelated capacity error can hide
missing validation.

One limit remains for display. When only an empty token matches
a param. marker, Rust can repeatedly consume zero bytes. K skips
zero-width matches to make progress. The resolver tests include
empty tokens. The differential display tests exclude this hanging
reference case.

## Results of the rerun

On compiler 9d7587d8 the library built and the three-engine replay
passed with no Rust source location configured. In the clean clone, the
full check compared 576 fixed vectors in 25 families, passed 114 tests
on each native engine and Wasm, and matched a million iterations in each
of 45 generated groups. It rejected 40 targeted mutations, 49 missing
sites and 46 skipped bindings. The unchanged contract-lower tests passed
205 with 3 ignored and exact-core-eval passed 25. The two suites
recorded 30 and 5 distinct K entries respectively.

The full check exited 1. The additional contract CLI returned 101 on six
targets with a stack overflow and an instruction budget overrun. The
paired stock control also failed. Their reported outcomes agree, with
1,793 passes, 83 failures and one ignored test each. The abort prevents
a complete count. See REPORT.md and oracle/cli-current.json. All
coverage rows remain partial pending integration of the operations in
BLOCKERS.md.
