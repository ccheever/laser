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

The oracle has 1,212 lines of Rust, Python and K test templates.
The scratch adapter has 287 lines of Rust and Python. These counts
exclude vectors, generated bindings and the shell entry. None is
counted as ported code. Run `./check.sh k` to build without Rust
source. `./check.sh quick` includes the Rust comparison and binding
controls. `./check.sh diff` adds mutations and records the result.
The default command also runs stock and linked tests. A failing
stock or linked suite makes that command fail. Inspect the two
failure lists and the case traces in evidence.json before attributing
any difference to K.

The permission check stages the module group's existing JSON store
with [the join](oracle/join.py). It accepts a serialized array and
returns zero for no cycle, a positive UTF-8 length on refusal, -1
for short storage or -2 for malformed transport. The host can retry
from the unchanged array. Run `./check.sh diff` for the differential
gate and `./check.sh bench` for the paired samples.

## Current boundaries

The table above names the intended public interface. The available
pieces are listed in [coverage.csv](coverage.csv). Native builds use
distinct symbol prefixes. In scratch, stage the frozen shared schema,
the path group's workspace policy and the lead's base snapshot. The
private join selects the module writer's store helpers and syntax lexer
definitions. Join the store before permissions. For the reader, join
store, declaration, implementation, package_views, schema and reader.
For shapes, join store, declaration and shapes. Build the standalone
predicates and the two joins in separate Wasm links.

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
with an empty store.

The integrated adapter calls the JSON, permission, capture, reader
and binding libraries. Operation 6, shape generation and provider
queries have differential coverage only. The provider queries take a
matched owner key, a selected export target or a captured document.
Host code still holds OS handles and Arc leases, transports serde
values and constructs syntax, plan and lowered view objects. It also
runs the unported declaration, selection and policy logic detailed
in [research.md](research.md). The root CLI runner does not yet
install this group's adapter.
