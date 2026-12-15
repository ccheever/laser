# Web census and admission

## What ran

[Observed] Rust 1.100.1 at the Exact3 pin compiled the unmodified method
bodies in a scratch tree. A child test of census reads the private
expected set. The scratch build adds that test and the link search path.
Source in RUST_TREE and the crate's existing tests stay unchanged.
A second tree replaces selected bodies for the integration run. See
[evidence](evidence.json) for pins, commands, counts and results.

[Observed] The original crate supplied 237 answers. These include a
compiled feed plan, the four omission keys from the census tests,
handler undercounts, conflicting classes, duplicate entries, binding
settlement, refusal order, reserved dataset words and account errors.
The 69 full-index comparisons observe all three sets after each of
23 transitions. They cover a document change, cache replay into only
one destination, empty and non-ASCII keys and repeated classes. The
fixture includes class sets larger than the two-class mixed exception.
Index outputs retain the first occurrence in bytewise key and class order.

[Observed] With 29 additional private-state and malformed-input cases
and one cross-group plan fixture, all 267 passed on native-o3, ASan/UBSan, Pilot and Wasm. The separate
native Rust run also compared one million generated dataset names with
projection::props::data_name and one million destination masks with
Census::record. Every 256th iteration also rejected invalid UTF-8.
These runs exercise classification. They give no distributional
evidence about complete app publications, timeouts, retries or caches.
The ownership and hatch placement helpers in sites.lsrk have K boundary
tests only.

[Observed] The final Lean runs approved 262 of 392 sites on each target.
The remaining 130 sites retain checks, including offsets derived from
row lengths, indexes into caller slices and arithmetic in the ordered
tables. The full index added 29 approved and 25 residual sites to
the 198/97 accounting and admission build. The site and replacement
helpers added another 23 approved and five residual sites. The claims consumer and its path import added
12 approved and three residual sites. The actual
Wasm tests ran under Node. The local clang first failed with
`posix_spawn failed: No such file or directory` because wasm-ld was
absent. Exposing the active toolchain's rust-lld as wasm-ld in scratch
fixed linking. The compiler itself stayed unchanged.

## State and dependencies

[Observed] Snapshot 006 of base supplies byte comparison, UTF-8 validation,
search and decimal parsing and rendering. WebSpan imports directly
from the lead's types.lsrk. Private records and helpers share a unit in
the order file. The standalone build stages records/names.lsrk with its
private dg_utf helper from the same group's vendored diagnostic text.
The path API supplies relative path offsets. After the integration merge at 85595e109, facts supplies
web_plan_baked_path. The standalone harness stages the sibling's own
two path functions and their PLAN_NONE definition. The combined web
module already contains those declarations. Census consumes the immutable
node, region and arm rows and marks visibility and dead-length claims.
A cross-group test uses the facts Rust fixture in both dead-length
extremes. The earlier linked adapter used Rust for these facts. Route
inclusion and active expression dependencies still come from Rust.

[Observed] The local data.lsrk implements the portion of contract/lower
dataset spelling, paint exceptions and projection host reservations
needed for authored_data. All word tables are in the source. There is
no Rust-to-K generation at build time. Full auth, compiler sessions,
JSON, source identities, snapshots and plan evaluation are open
dependencies. See [integration notes](NOTES.md) for the requested row.

[Observed] A sorted arena built per call settles each required item,
compressing the observed classes to missing, single, markup/script pair
or conflict and retaining a build bit. The independent full index returns
all classes. The refusal table implements both replacing admission and
first-wins insertion, with distinct keys for command sites. A caller
can discard a failed call and retry from immutable bytes. Inserting a
reverse-ordered key moves a suffix, so this approach takes quadratic
time in the worst case. Rebuilding tables also repeats work the Rust
publisher does once. Cross-document execution still uses Rust maps.
Projection directly clears handlers. Activation cache and region
transactions mutate the maps. Other groups must emit deltas before K
can be the sole publication owner.

## Audit and limitations

[Observed] The explicit mutation gate first builds and runs an unchanged
Wasm control, then requires an assertion failure on each of 35 changed
programs. The larger kmutate audit exercised all candidates on common
and census, and sampled the other files. The audit uses the actual
private functions and a reduced import closure to keep each link small.
The three-arm differential and released Wasm runs use the full imports.
The first sweep used the smaller accounting corpus. Later sweeps used
the expanded corpus available at the time. Initial survivors included
propagation of short writes, the exact handler prefix, the wrong mixed
pair in either order, malformed UTF-8, a hint at offset zero and a
zero command distinct from absent. The boundary tests and targeted
rechecks preserve those fixes. [Equivalent edits](mutation-survivors.tsv)
are documented individually. A sampled sweep cannot rule out other
misses.

[Observed] The alternating [baseline](baseline.json) compares a million
one_handler calls per process, including construction of the owned error
on both sides. The unchanged Rust method was compiled with rustc -O.
The other arm used the generated binding and a release K archive.
Median elapsed time was 6.20 ms for Rust and 15.91 ms for K. Both
median process peaks were 2,164 KiB. Startup is excluded from elapsed
time and included in RSS. The ABI, allocation and shared host load
matter at this scale. This result measures only one small method.

[Observed] The nine implementation sweeps attempted 449 of 1,553
possible faults in the inspected source snapshots. They refused 423
initially. Seventeen of the 26 survivors required new tests. Twenty
targeted changes, including alternate positions for repeated operators,
then failed their comparisons. The last two exposed the importance of
a duplicate binding whose first owner is node zero, and a malformed
intermediate offset even when the last offset consumes the entire table.
The other nine edits are equivalent under the documented output contract.
