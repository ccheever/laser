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

[Observed] With 30 additional private-state and malformed-input cases
and one cross-group plan fixture, all 268 passed on native-o3, ASan/UBSan, Pilot and Wasm. The separate
native Rust run also compared one million generated dataset names with
projection::props::data_name and one million destination masks with
Census::record. Every 256th iteration also rejected invalid UTF-8.
These runs exercise classification. They give no distributional
evidence about complete app publications, timeouts, retries or caches.
The ownership and hatch placement helpers in sites.lsrk have K boundary
tests only.

[Observed] The final Lean runs approved 289 of 432 sites on each target.
The remaining 143 sites retain checks, including offsets derived from
row lengths, indexes into caller slices and arithmetic in the ordered
tables. The earlier 9d7587d8 runs are superseded for these counts.
The new Lean checker ran against the joined production sources. The actual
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
publisher does once. The lead accepted WebCensusEmission at the integration merge d4768576f.
The K consumer validates both byte spans and the destination mask before
serializing an event. A cache entry from another document can still
contribute a publication class. Live publication still uses Rust maps.
Projection directly clears handlers. Activation cache and region
transactions mutate the maps. Other groups must emit deltas before K
can be the sole publication owner.

## Audit and limitations

[Observed] The explicit mutation gate first builds and runs an unchanged
Wasm control, then requires an assertion failure on each of 38 changed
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
Median elapsed time was 5.68 ms for Rust and 19.01 ms for K. Both
median process peaks were 2,316 KiB. Startup is excluded from elapsed
time and included in RSS. The ABI, allocation and shared host load
matter at this scale. This result measures only one small method.

[Observed] Across ten implementation files kmutate attempted 465 of
1,700 possible changes. It rejected 435 initially. Nine of the 30
survivors are equivalent. Twenty targeted comparisons cover the first
17 behavior changes and alternate operator positions. Two of these
needed both node zero as a first owner and a malformed intermediate
end offset whose last offset still consumed the table. The last four
exposed incomplete tests for a zero-length key and class at exact
capacity and an odd-length span table with two otherwise valid handles.
On the second sweep all 16 delta faults were refused.
The first nine sweeps use compiler 9d7587d8. The typed emission sweep,
38 explicit mutations, complete vector comparison and baseline use
91ed8193 and its updated Lean checker.

## Integrated experiment

[Observed] Cargo ran the original library, all 86 test targets and
documentation tests on a scratch overlay. It ran the three assigned
integration targets once, with the library. Of the remaining 83 targets,
the first 52 ran in groups of four to limit disk use. Once free space
increased, the last 31 shared one invocation. The one doc test passed.
Totals are 1,033 passed, 51 failed and 250 ignored. The 51 failures
include the four missing TypeScript tools cases and the development
popover receipt. The Rust test bodies are unchanged. The lead's Linux
runner disables Internet sockets. [Raw output](oracle/failures/exact-static-web.txt)
includes messages from nested test processes. Count the enclosing Cargo
targets once. Comparing panic names, all stock names appeared, plus
every_browser_fixture_script_parses_without_a_browser, which requires
the unavailable rolldown/parseAst module. Matching names alone cannot
rule out additional defects.

[Observed] The dependent exact-web-routes-check first passed 83, failed
eight and ignored 21. Two tests wrote files into the workspace target
directory. Using CARGO_TARGET_DIR outside the tree left that directory
absent. Creating it and rerunning the unchanged test executable passed
85, failed six and ignored 21. The six panic names match the lead's stock
failures. Both the [first run](oracle/failures/routes-before-output-directory.txt)
and [repeat](oracle/failures/exact-web-routes-check.txt) are preserved.
The driver now creates the directory before running the tests.

[Observed] The test-thread trace saw 25 distinct K bindings in the
package and 15 in the dependent. A trace row records the first successful
binding call with that name per thread. It is not a call-volume measure.
The package run used the 9d7587d8 archive linked before the separate
full-index, refusal, site, claims and emission consumer modules were
added. The fresh 91ed8193 checks cover both targets, replay, the generated
native comparison and benchmark. The older integration failures and
mixed ownership prevent a rung 3 claim. The test files remain at rung 0.

[Observed] The repository gate exceeded its 60-second wall budget. Its
four parts passed separately on the merged tree, including 22 caps tests
and the check of 2,028 references across 45,954 files. See the
[combined timeout output](oracle/failures/repository.txt).
