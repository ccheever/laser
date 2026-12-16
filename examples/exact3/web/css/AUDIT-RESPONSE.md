# CSS audit response

The independent review confirmed both source rows as partial at rung 2.
No row is promoted here.

## F1. Declaration and class sorting

Both K insertion sorts are now bottom-up stable merge sorts. Each merge
copies just the left run into a reusable arena, compares the next two
rows and takes the left row on ties. The output cursor stays below the
unread right cursor until the left run is consumed. The pass width
doubles only when another pass is needed. Allocation failure is -4.

The differential normalizer constructs 120,000 declarations in descending
Print property order. Distinct values within each key check stable order.
It compares the normalized output for the entire 2,431,960-byte input to Rust and
records both elapsed times under reverse_order. The workload differs from the
auditor's 1.9 MB case, so the timings are not directly comparable. Class order is
checked by Rust sheet traces, including 37 candidates and tied savings.
There is no class-sort timing claim.

## F2. Bypasses and observation

oracle/gates.py enumerates adapter entries and generated binding calls.
It requires a matching fixture for each. The harness links real adapter
methods against the generated K library and checks return bytes, state
and side effects. Each Rust specialization skips one entry, supplies
its expected answer and must fail the per-entry return check. Six
additional controls substitute zero at the original binding sites.
The positive fixture must pass first. The file locator and external
validator are host fixtures outside the claimed logic.

oracle/integrate.py treats a missing observation file as zero hits.
Every executed scoped and module test must be observed by name. A
missing return, an incomplete run, a different failure set or a failed
paired publication comparison blocks advancement. The stock and linked
suites compare failure names, exit codes and totals. The dependent and
whole web comparisons follow the scoped prerequisites.

## F3. Boundary mutations

| Edit | New comparison | Refusing test |
|---|---|---|
| M2, admit a 13-byte shorthand as a corner | The alias followed by three longhands stays expanded. A complete longhand set can fold. | web_css_normal_27 |
| M3, skip a slash at offset zero | Leading slash, later slash and no slash in a complete corner set | web_css_normal_28 |
| M4, omit CR from JSON whitespace | CR around literals, ordinary whitespace and invalid vertical whitespace | web_css_fold_58 |
| M8, shorten rank 36 | Compare 36 prior hoists plus candidates of lengths 10, 11, 13 and 14, including rules and final attributes | web_css_rank_69 |

The Rust generators in oracle/normalize.rs, oracle/traces.rs and
oracle/generated.rs supply the expected answers. The first comparison
that distinguishes M8 has eleven bytes. A class can still be named e10
when its width was charged incorrectly. M7 is equivalent for the
reason in mutation-survivors.tsv.

The independent reviewer ran all 13 original files on compiler
3214567e49a7c269f30b969994aa3e2fde1541a2 with no sampled survivors.
Six of the older lane records said 335a4d45. The unchanged-file records
retain the original lane pin and identify the independent rerun.
Their post-review input digests identify the cache boundary. No claim
is made to have the reviewer's raw logs. Changed implementations use
new local sweeps. The focused check runs fixed Rust vectors first and
only then the remaining invariant tests. An additional guard stage
replays surviving edits, including allocation failures with a one-byte
arena. A syntax refusal is separate from a behavioral rejection.

## F4. Integration evidence

The old module-only rung 3 block is withdrawn. check.sh writes a rung 3
block only after a successful full run. A failed or scoped attempt has
a separate record. The presence of a matching stock failure alone
cannot establish direct K coverage.

## Other observations and remaining ownership

Plan initialization scans UTF-8 pieces, including a multibyte character
at the loan boundary. The K test exercises clamped growth at and around
2^31 and u32::MAX. The adapter caps retries, splits maps between files
and applies K-produced motion updates without flattening other assets.
A single oversized input, output, map entry or offset table remains
outside the ABI. The caller still owns persistent sheet buffers, viewport
and lowering facts, validation and file discovery. See NOTES.md.

The events group's existing plan reader now supplies gesture declaration
facts in the isolated adapter. It uses the shared string view and stops
at a malformed opcode. The probe contrasts a gesture, a case mismatch
and a bad leading opcode. No second coverage row is taken for events.rs.
The base check compares all seven vendored files with the newest
snapshot. The CSS property table continues to use the styles group's
Print rows. The numerical path retains its Rust comparisons.

## Sweep totals

The six changed K files accounted for 80 sampled edits. The initial
tests refused 66, focused follow-ups refused 11 and three equivalent
edits are explained in the TSV. The follow-ups include invalid state
headers, disabled and finalized replay, out-of-range delta IDs and a
failed class merge allocation. The seven unchanged files add 12
behavioral refusals and one range-token syntax error. Across the 13
files this gives 89 behavioral refusals, three equivalents, one syntax
error and 28 separate hand-seeded rejections. M7 is listed separately
from the sampled edits. The audit command verified all 13 cached inputs
with RUST_TREE unset.
