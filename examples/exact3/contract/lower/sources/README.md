# Contract lowering · sources

The synchronous interface follows [PLAN](../PLAN.md). The caller lends a
checked syntax and type generation and disjoint output and work slices.
Text ranges use UTF-8 byte offsets, ordinals are u32, CL_NONE is absent.
K chooses rows and order. The job owns the buffers, commits the indicated
prefix on success and drops scratch on return. A failed capacity request
discards unpublished output. The entry and expression groups supply the
builder, checked scopes and expression code. No pointer outlives a call.

## Interface and ownership

These are the target interfaces. [Coverage](coverage.csv) records the
implemented subset. Names in the right column are the K owners.

| Rust module and item | K operation and state |
|---|---|
| root_names::first, slots | cl_root_names_first, cl_root_names_slots build first-declaration indices, state before mutation |
| fetches::Fetch (method, url, origin, params, headers, body, document, pointer, paging, secret) | ClFetch in the frozen schema, cl_sources_check builds the request, ordered diagnostics and paging |
| fetches::header_secrets | cl_header_secrets owns ordered secret ranges and originating line indices |
| fetches::send_using | cl_send_using owns statement selection including nested calls and optional command sends |
| fetches::check, Lowerer::declared_sources | cl_sources_check, cl_declared_sources own declaration admission, signatures and served restrictions |
| Lowerer::declare_module_sources | cl_declare_module_sources owns used declarations, conflicts, sorted source and module publication |
| module_sources::mark_compiled_effects | cl_mark_compiled_effects owns substitute selection and edits |
| Lowerer::resource_args | cl_resource_args owns resource order, keep and scope decisions, argument, gate, page and context requests |
| Lowerer::lower_pages | cl_lower_pages owns page checks and request sequence |
| SurfaceType | ClSurfaceType tags 0–11 in order Number, String, Enum, Bool, Unit, Option, List, Record, NestedRecord, NestedList, Action, Unknown. cl_sources_checked owns expansion and payload order |
| Lowerer::surface | cl_surface owns call form, signature capture, argument compilation order and publication |
| Lowerer::timers, sequences | cl_declare_timers, cl_sequences own action selection, intervals, options, defaults, gates and sequence rows |
| tools::SKIPPED, RUN | cl_sources_command classifies immutable command names |
| Lowerer::tools | cl_tools owns root and condition checks, reachability, first refusal and row order |

Run `./check.sh` in the environment in PORTING.md. The benchmark
`./check.sh bench` compares RFC 6901 acceptance on the same mixed set of
valid and invalid UTF-8 strings (valid UTF-8, mixed pointer syntax).
Time alternating batches of both optimized implementations, retaining raw
nanoseconds and process peak RSS. No parity inference from shared-host times.
