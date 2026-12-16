# Exact3 TypeScript session carrier

Experimental port of engine/js-carrier. The table fixes the target interface.
[Coverage](coverage.csv) distinguishes implemented work from plans.
Shipping Rust stays in place.

| Rust surface | K counterpart and owner |
| --- | --- |
| Options, Clone, Default, mode, config, bundle_timeout, counts | jc_default and jc_admit choose development, engine settings, duration and ordered rejection. Clones share the work ledger. |
| Counts, Clone, Default, Counts::read | jc_count updates the locked ledger. Readers borrow a snapshot. Release builds omit instrumentation. |
| Work, Clone, Copy, Debug, Default, PartialEq, Eq, threads, joined, bundles, runtimes, dropped, asked, invoked, answered | Eight u64 counters in declaration order. K owns accounting, the ABI projects a Rust value. |
| start_app, start_collection_app, start_module_app, app_carriers | jc_launch selects the session entry and collection linkage. The session owns the opened application. |
| Carrier, Carrier::start, Carrier::ask, Drop | jc_worker and jc_post own ordered dispatch, lazy execution or sticky failure, closing, loss and join decisions. The host holds channel endpoints, callback closures and thread handles. |
| Scope, Scope::of, Clone, Copy, Debug, PartialEq, Eq, door, generation, login | jc_scope projects the two halves of the door id and both generation words. jc_same compares all four. |
| AccountJsCarrier, AccountJsCarrier::new, scope, settled | jc_account owns the optional live scope, next key and outstanding calls. Only the door side holds opaque capability handles. |
| AccountJsCarrier::pump, follow, ask | jc_pump controls rereads, delivery, dispatch and retirement. jc_owed owns key lookup, removal and ordered failure on loss. |
| AccountJsCarrier::join_retired, Drop | jc_reap selects finished handles or drains all after retirement. |
| Internal Deadline and output | jc_clock and jc_output own remaining time, sleep cap, operation sequence, failure precedence and cleanup. Host supplies monotonic samples, files, child and OS completions. |
| Internal Compiled, Shared, BuildFailure, Execution | jc_build, jc_keep, jc_run and jc_message control source selection, build and open order, publication under lock, wire calls, diagnostics and replies. Dependency handles stay opaque. |

Jobs are private to the caller. A driver executes one requested effect and
resumes the same job. Finished calls consume their capability once. A runtime
never receives a capability. Cache publication happens only after successful
open within the deadline. Times travel as seconds and subsecond nanoseconds.
Text arguments originate as UTF-8 Rust strings. Counts and offsets inside a
loan fit u32. A trap discards unpublished results.

## Reproduction

Set RUST_TREE to the pinned Exact3 checkout and provide the compiler, Lean
checker, pins, Cargo target and cache through the port environment.
Run `./check.sh` for evidence and `./check.sh bench` for paired samples.
The native application tests require Exact3's esbuild and tsc distribution.

The first slice uses 83 Rust oracle lines and 92 Python driver lines. No adapter yet.
