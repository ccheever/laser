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
| Loader::reached_with_fixes | cli_reached_with_fixes | walk owns reachable units and writable fixes |
| Loader::data_only, use_fix | cli_data_only, cli_use_fix | scoped unit and proposed edge list |
| Loader::shown, clash, specifier | cli_import_shown, cli_import_clash, cli_import_specifier | fix walk borrows paths and declarations |
| apply, use_fixes, unreached | cli_apply_uses, cli_use_fixes, cli_import_unreached | edit writer and discovery walk |
| ImportScopes, Loader::import_scopes, scope_of, declaration_shapes | pair of unique and scope tables, cli_import_scopes, cli_scope_of, cli_declaration_shapes | walk owns scope order, graph owns imports and views |

A call borrows initialized slices synchronously. Its owner publishes only the
returned prefix and releases temporary storage on every exit. Failed capacity
requests can be retried with new backing. Traps discard the attempt with unknown
charge. Shipping Rust remains in place.

## Building and interpreting the result

Run `./check.sh` for the local Rust oracles, native release libraries,
Lean site counts, three-arm tests, Wasm, mutations, the control and
adapter suites and an instrumented run of the assigned cases. Run
`./check.sh bench` for paired recovery samples, including the original
method and a benchmark-only Rust join with the same packed keys,
stable identity mapping and survivor cloning. Both commands take their tool
and tree paths from the environment. Products go in
`$CARGO_TARGET_DIR/cli-imports`. A test-only Rust workspace there
contains the adapter. The check restores the original source first.
The unmodified integration tests run under Cargo with two test threads.
If the integration binary aborts on a small-stack case, the harness
runs each interrupted stack test separately and then all remaining
identities, preserving failures. A successful comparison can include
pre-existing failures. Read `integrated_clean` and each suite's exit,
failure names and aborts before drawing conclusions.

The K library build needs no Rust checkout. Stage the modules listed in
[order](order) via [stage.py](oracle/stage.py), then build imports.lsrk
with `laser build imports.lsrk --lean --release --emit-abi abi --static-lib libimports.a`.
The member list library stages the syntax provider, member_join.lsrk
and its own tests via [member_join.py](oracle/member_join.py). This
keeps the syntax owner's declarations separate from the CLI schema.
The main root uses the paths group's workspace_policy and the lead's
shared context and diagnostics unchanged. The separate fix_walk library imports the shared CliRange and
workspace path comparator. All libraries use the generated Rust ABI.

## Current implementation

| Module | K decisions | Retained Rust responsibilities |
|---|---|---|
| entry_file | Root containment, overlay key identity and priority, missing leaf join, policy dispatch and each child or leaf request | Opening and canonicalizing, host handles, missing-parent requests, read errors and payloads |
| helpers | Status and intrinsic lookup, quoted choices, unknown-name text, use descriptions and diagnostic row assembly | Plan roster, declarations, related locations and conversion to CompileError |
| home | JSON names, path joins, package boundary, manifest containment, slash normalization and prefix | Ancestor enumeration, canonicalization, lossy conversion and linked-root selection |
| library | Private design admission, JSON exports, self subpaths, deepest owner, cache lookup, alias selection and ordering | File reads, syntax payloads and re-export recursion |
| members | Host grouping, name IDs, action membership, relative admission, owner errors, duplicate pair, shared names, listing map, splice order, eight splice lists, deferred actions and pathless refusal | Loader and resolution, collecting declarations, moving typed payloads and some diagnostic text |
| packages | JSON metadata, design selection, namespace, first root and manifest, containment | Ancestor discovery, host reads, digesting, source IDs and watcher effects |
| refused | Text and path identity, message and declaration matching, interval, passed actions, suppression, phase order and deduplication | Refused storage, single-error iteration over hidden declarations and payload transfer |
| uses | Reached set, writable fixes, adjacency lists, iterative dependency order, collision policy, BOM and comment preserving edits | Declarations and maps, resolution, edge admission and diagnostics, scope insertion, fix grouping, directory search and retries |

K-owned workspaces use local arenas and initialized output loans. Index
IDs refer to their input tables until the adapter copies the answer.
The adapter still depends on valid in-memory Rust sizes and uses checked
conversions or assertions for unsupported capacities. It does not
stream fields beyond one u32 loan. This rules out production adoption.

## Evidence scope

The test harness has 653 lines of Rust and 1359 lines of Python outside
the adapter. The adapter has 384 Rust lines and 291 Python lines,
including the replacement fragments embedded in install.py. These
figures exclude generated bindings, vectors, shared CLI utilities,
the shell entry point and all K. None count toward port coverage.

The case trace in [entries.json](oracle/entries.json) is the set of calls
observed per test, independent of Cargo's pass count. The formatting
case in members.rs calls only the separate syntax crate. The check
also runs this exact case separately with the syntax formatter adapter. The all-arm
vectors contain specific operations from fixtures and generated inputs.
They do not encode whole compiler runs. The entry probes enumerate
installed calls, run each generated binding
with an unchanged result, then invert its scalar return after the FFI.
Both skipping the call and returning the original answer despite the
inverted scalar must fail. The adapter body hashes check the installed
Rust source separately. These probes test scalar dependence in isolated
binding calls. Only the case trace shows the integrated coverage.
Six entries also have original-method bypass controls in the Rust
differential drivers. Many graph operations remain in the Rust loader.

The audit records in oracle/audits include per-input hashes, the pin
and raw results. A changed input invalidates its record. The separate
fix walk uses `oracle/sweeps.py` after the replay stage to sample 40
sites with two jobs. The quick stage runs acyclic cases first. Publish
the resulting fix-audit.json as oracle/audits/fix_walk.json only after
investigating the outcomes. The original nine files retain their
two-site samples.

Build name_table.lsrk separately with the same shared, text and
workspace_policy dependencies as the fix walk. cli_import_ids takes
a byte loan and exclusive ends. It returns the number of distinct keys,
one first-equivalent index per input and the distinct first indices in
ascending order. Mode false compares bytes, true compares Unix paths.
Regenerate its sample with keys.sweep on the staged inputs. Keep the
audit JSON and explain each surviving mutation in the ledger.

The metadata reader stages snapshot files by content, then builds
the paths group's manifest and exports roots unchanged. meta.sweep
uses the staged folder and rust_args generated from the Contract
Cargo artifacts. The JSON comparison selects the raw_value build.
The check can reuse its scratch index only after restoring the eight
source files, checking the archive inventory, file modes, symlinks
and bytes, and verifying the complete index. A mismatch triggers
the lead's fresh stock setup. Both Cargo suites run in either case.

The syntax formatter join uses the vendored lex, tree and format
files with the syntax group's shared declarations and CST builder.
oracle/formatter.py compares the joined source with the producer's
join before building. It uses the syntax group's unchanged adapter
installer to connect the pinned parser and typed document codec.
The line counts above exclude that external installer and codec.
The formatter-only case is a separate Rust test binary and adds no
hits to the native CLI trace. checks.csv counts that trace only.

The choices root imports name_table, workspace_policy and text.
choice.prepare extracts the stock Rust message body from helpers.rs
and supplies only the surrounding scope, use and error types.
choice.sweep runs on the staged source, test and fixture files.
The separate entry capture runs the original library test with the
same instrumented archive after the assigned integration tests.
