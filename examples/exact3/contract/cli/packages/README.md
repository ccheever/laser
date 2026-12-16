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

The initial harness contains 213 Rust and Python lines and the scratch
adapter 30 lines, excluding vectors and generated bindings. These are
scaffolding. Run `./check.sh k` to build without Rust source.

The permission check stages the module group's existing JSON store
with [the join](oracle/join.py). It accepts a serialized array and
returns zero for no cycle, a positive UTF-8 length on refusal, -1
for short storage or -2 for malformed transport. The host can retry
from the unchanged array. Run `./check.sh diff` for the differential
gate and `./check.sh bench` for the paired samples.
