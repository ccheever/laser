# Contract imports

The import walk borrows a graph and syntax leases for one load. The following
table fixes the interface targets. See [coverage](coverage.csv) for implemented
subsets. Shared records use the IDs and optional cells in [PLAN](../PLAN.md).
Names below include crate and parent visibility.

| Rust item in sources | K interface | Owner |
|---|---|---|
| entry_file::EntrySource {key,text} | CliEntrySource | graph after success |
| read_entry_source, read_relative | cli_read_entry_source, cli_read_relative | entry walk, host directory handles |
| helpers::builtin_types, compiler_call | cli_builtin_types, cli_compiler_call | type and call rosters borrowed by scope |
| declarations, described, unknown | cli_declarations, cli_described, cli_unknown | unit order and diagnostic batch |
| unreadable_target, name_error, use_error | cli_unreadable_target, cli_name_error, cli_use_error | diagnostic batch and related location list |
| home::home, named_home, linked_home | cli_home, cli_named_home, cli_linked_home | identity walk, graph retains published home |
| library::Library {components,read,packages}, read | CliLibrary, cli_library_read | library walk owns visited files, cache and sorted IDs |
| members::Part {component,line,unit}, Unit::loads | CliPart, cli_loads | unit owns parts after successful resolution |
| Loader::link_members, prepare_members | cli_link_members, cli_prepare_members | walk owns ordered listing and duplicate checks |
| Loader::listed_by, bindings_by_file_from | cli_listed_by, cli_bindings_by_file_from | walk borrows file summaries |
| Loader::splice_members, standalone_members | cli_splice_members, cli_standalone_members | unit consumes blocks, diagnostic batch retains deferred errors |
| packages::packages, origin, named | cli_packages, cli_import_origin, cli_import_named | package discovery owns link order and manifests |
| designs, read, sources | cli_import_designs, cli_import_read, cli_import_sources | graph owns design and consultation lists |
| refused::Refused {errors,data_words,hidden,whole} | CliRefused | recovery owns hidden names and errors |
| Refused::join, hides | cli_refused_join, cli_refused_hides | recovery retains first occurrence, transfers result once |
| uses::UseLine {line,text}, UseFix {unit,path,lines,unresolved,brings,error} | CliUseLine, CliUseFix | fix set retains line and error IDs |
| Loader::data_only, use_fix | cli_data_only, cli_use_fix | scoped unit and proposed edge list |
| Loader::shown, clash, specifier | cli_import_shown, cli_import_clash, cli_import_specifier | fix walk borrows paths and declarations |
| apply, use_fixes, unreached | cli_apply_uses, cli_use_fixes, cli_import_unreached | edit writer and discovery walk |
| ImportScopes, Loader::import_scopes, scope_of, declaration_shapes | pair of unique and scope tables, cli_import_scopes, cli_scope_of, cli_declaration_shapes | walk owns scope order, graph owns imports and views |

A call borrows initialized slices synchronously. Its owner publishes only the
returned prefix and releases temporary storage on every exit. Failed capacity
requests can be retried with new backing. Traps discard the attempt with unknown
charge. Shipping Rust remains in place.

Run `./check.sh` in the lane environment or with RUST_TREE and the compiler,
pin and cache variables from PORTING. The planned benchmark is ordered recovery
of diagnostics with repeated keys, comparing paired alternating warm optimized
loops and a Rust repeat control. Report raw times, spread and storage. A tie
or missing integrated measurement leaves replacement undecided.
