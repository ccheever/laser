# Contract package declarations

This group owns the declaration reader and package view projection in
[the CLI plan](../PLAN.md). The table fixes names and ownership ahead
of implementation. [Coverage](coverage.csv) records actual progress.

| Rust module and item | K counterpart | State owner |
|---|---|---|
| declaration::Refusal::{AtUse, AtDeclaration} | CliDeclarationRefusal (22) | Reader owns message or ordered diagnostic list |
| declaration::Declaration {file, requirements, implementations} | CliPackageDeclaration (23) | Graph holds the published file, metadata and endorsement leases |
| declaration::read | cli_declaration_read | Reader stages shapes, uses, modules and diagnostics, caller retains consulted paths |
| declaration::HOST_SCHEMES | cli_host_scheme | Immutable spelling table |
| declaration::agent_words | cli_agent_words | Reader validates types and owns the JSON result |
| files::DeclarationFiles {texts, boundary, opens}, Default | CliDeclarationFiles (24), cli_capture_begin | One source resolution owns the canonical path index and pinned text leases |
| DeclarationFiles::{read, read_at} | cli_capture_read, cli_capture_read_at | Capture owns misses and commits successes, workspace supplies canonicalization and reads |
| implementation::Endorsed {subpath, file, json, digest} | CliEndorsed (25) | Reader owns the sorted list, each row pins a parsed document |
| implementation::{read, exported_owner, endorsed} | cli_implementation_read, cli_exported_owner, cli_endorsed | Reader owns owner selection, target sets, policy and digests |
| implementation::{group_members, groups} | cli_group_members, cli_groups | Reader owns ordered members and first error |
| json::{HOLDS, is_json, json_holds} | CLI_JSON_HOLDS, cli_is_json, cli_json_holds | Stateless UTF-8 predicates and diagnostic text |
| permissions::acyclic | cli_acyclic | Reader owns target ordering, active path, edge cursors and first cycle |
| schema::read | cli_schema_read | Reader owns synthesized modules, module schema supplies type and tag conversions |
| package_views::export | paths::cli_package_target | Paths owns export selection |
| package_views::PackageView {tag, extension, package, displayed, binds, agent, declared} | CliPackageView (80) | View table pins declaration and lowerer metadata |
| package_views::DeclarationError {id, message} | CliDeclarationError (81) | View pass owns the first refusal |
| package_views::{placed, declared_with, standard_with} | cli_placed, cli_declared_with, cli_standard_with | View pass owns tag set, duplicate checks and discovery order |
| package_views::{dependencies, located, read} | cli_dependencies, cli_located, cli_package_read | View pass owns ancestor scan and JSON, workspace executes requests |
| package_views::local | cli_package_local | View pass owns scope rewrites, required props and defaults |

Re-exports of files and implementation use their defining entries.
The declaration order and tags are in [shared.lsrk](../shared.lsrk).
Borrowed bytes last one call. Indices use u32 with 0xffffffff reserved
for absence. Release temporary storage after copying published results.
Discard unpublished output on failure or trap.

Run `./check.sh` with the port environment and RUST_TREE pointing
at the pinned checkout. The named baseline is a batch of JSON type
queries on identical UTF-8 strings. Compare optimized builds on paired
wall times, checking the same answer count and recording peak RSS.

The oracle has 3,145 lines of Rust, Python and K test templates.
The scratch adapter has 784 lines of Rust and Python. Both counts
exclude vectors, generated bindings, the shell entry and reproducers.
None of the scaffolding earns coverage.

| Command | Scope |
|---|---|
| `./check.sh k` | Build and replay from the committed K and vectors, without the Rust checkout |
| `./check.sh quick` | Add Rust harvest comparisons, binding controls and 512 seeded rounds |
| `./check.sh diff` | Use a million rounds per entry, verify mutation results and write evidence |
| `./check.sh` | Also compare stock and adapted Contract and exact-agent-mcp suites |
| `./check.sh bench` | Refresh the five paired predicate samples |

The default command runs integration after the differential checks
using the lead's four-slot gate and separate Cargo targets. It fails on
a changed named outcome, a missing failure, an incomplete integration
run or missing packages.rs placement coverage. Matched stock failures
stay in evidence with `rung3_passed=false`. A successful comparison
can therefore coexist with failing Cargo tests. The pin, join, shared
inputs, vectors and generated tests identify each mutation result.
A changed input invalidates reuse. The check compares surviving edits
with the reviewed ledger.

The updated sweeps run the Wasm replay first. For the tiny fixed
permission graphs a test-only guard refuses a walk that takes over
65,536 iterations from one root. The native run restores the original
source of each mutant. For JSON and permissions
(including the raw store), surviving mutants are rebuilt as native
libraries. The JSON run first compares 100,000 predicates. Each
remaining mutant sees the million relevant inputs from the normal
generator. The check saves the seed before each type and permission
case and recomputes Rust answers on replay. The seeds contain no
answers. Capture faults that survive the fixed vectors use the full
instrumented generator. An unchanged copy must pass each stage.

## Current boundaries

The table above names the intended public interface. The available
pieces are listed in [coverage.csv](coverage.csv). Native builds use
distinct symbol prefixes. In scratch, stage the frozen shared schema,
the path group's workspace policy and the lead's base snapshot. The
private join selects the module writer's store helpers and syntax lexer
definitions. Join the store before permissions. For the reader, join
store, declaration, implementation, package_views, schema and reader.
For shapes, join store, declaration and shapes. The typed join in
oracle/join.py imports the private records from frames.lsrk and adds
the value stack, signature traversal and schema producer. Four separate
Wasm links avoid duplicate exported helpers.

| Query | Input and operation | Published output |
|---|---|---|
| 0 | Agent vocabulary | Validated JSON text |
| 1 | Image descriptor | Empty success or first error |
| 2 | Package manifest | Ordered dependency names |
| 3 | Package document and requested tag | Boolean text |
| 4 | Group object and name | Ordered member sources |
| 5 | Group object and declared names | First error or panic status |
| 6 | Module schema and digest | Operation entries, extensions and requests |
| 7 | Package string | Extension after the last slash |
| 8 | Identity, selected package and pinned flag | First identity refusal |
| 9 | Tag, prior package or null, new package | Insert, keep or collision message |

Reader queries take UTF-8 bytes and two scratch loans. Byte zero
distinguishes success, refusal and an original Map indexing panic.
Names have little-endian u32 byte lengths. The shape call returns
the result ID in word 4 of the module store, with the caller's span
lease in each generated node. On capacity failure the caller retries
from the original bytes. The capture protocol keeps published entries
across calls, allows only one pending operation and reuses a read
reply when the caller expands its backing. A new resolution starts
with an empty store. The six u32 header words hold row count, byte
cursor, low attempt word, pending effect, staged length or result ID,
and high attempt word. Completions echo both attempt words as u64.
The counter advances only when K requests an open.

## Typed inputs and integration

The Rust boundary borrows an existing Value as a preorder tape of u64
pairs with a disjoint UTF-8 loan. Tags 1 through 4 delimit containers,
5 and 6 give the lengths of keys and strings, 7 means null, 8 and 12
carry true and false, and 9 through 11 carry unsigned, signed and
binary64 bits. K builds the value graph, checks nesting, orders maps
and stores results. Only K writes the row directory and payloads.
The typed entry returns 0 for success, 1 for the original refusal,
2 for an original panic, -1 for retry and -2 for invalid transport.
Word 4 names the answer. Scalar results use word 5. Schema processing
also publishes the local flag and deferred error in words 6 and 7.

| Typed operation | Work in K |
|---|---|
| 0, 1, 4, 5, 7, 8, 9 | Same semantics as the byte queries above |
| 10, 11 | Field rows and nested type expressions |
| 12, 13, 14 | Shape option paths, bytes reachability and bare type ranges |
| 15 | Permission traversal, ordered targets and first cycle |
| 16 | Sorted unique tags and export keys |
| 17, 18 | Ordered schema operations, including an error after a valid prefix, and request strings |

Seven libraries link into the CLI copy. The separate permissions
library also exercises the raw JSON transport. The provider library
formats the owner, checks export targets and hashes original bytes.
The capture index compares path components in K and preserves stable
text IDs across insertions. Rust holds Arc handles and the resolver
boundary, executes OS reads, lends plan and Value data, and constructs
the returned syntax and lowerer types. Rust still runs the policies
and decoders listed in [coverage.csv](coverage.csv). The root CLI
runner does not yet install this group's adapter.

The files under repro/ isolate incomplete boundaries. They belong
beside scratch copies of the joined reader, files, shared and path
modules and the lead's source_graph.lsrk. The passing examples show
what the current helpers can express. They provide no coverage credit.
