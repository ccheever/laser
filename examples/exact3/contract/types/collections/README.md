# Collections

Run ./check.sh to harvest Rust answers, replay K, inject faults,
compare the adapted API with its original and run contract-types and
contract-analyze. The build mode verifies the standalone K graph.
Use audit for independent mutations and bench for the paired samples.

| Rust API | K entry point | Result |
|---|---|---|
| collection_count_error | ct_collections_count | refusal with first site |
| Shapes::named_origin_add | ct_collections_lookup | bool |
| Shapes::write_id_site | ct_collections_lookup | write index or absence |

K selects the row, resolves names and write sites, checks key and field
types, enforces binder scope and constructs refusal messages. The syntax
and shape owners lend rows and UTF-8 fragments. The adapter gives each
span a stable positive ID for one call, returns the original references
and releases scratch storage. A short output triggers a fresh attempt.
K plans owner publication for members from different files, chooses
the action owner of each write, validates the virtualized list and
walks expanded placements with an explicit stack. Only two arm
results per node are needed for the first conflict. K still evaluates
later arms before raising that conflict. A path comparison walks
parents to report the outermost pair of distinct uses. K requests
type inference or record-field inference at the relevant expression.
Rust supplies the shape and syntax projections, applies the returned
plan to the checker’s public maps and provides those inference services.
The original inline width test stays in place. The unmodified Rust suites remain the source of expected
results.

## Scaffolding

These line counts exclude generated bindings and the parent runner.

| Source | Lines |
|---|---:|
| Rust oracle and generators | 1143 |
| Rust projections | 787 |
| Rust adapter | 381 |
| Rust benchmarks | 98 |
| Python | 384 |
| K private probes | 335 |
| Shell | 24 |
