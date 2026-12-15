# Publication data

The interface below maps the Rust surface to its K destination, including
crate-visible items. See coverage.csv for what is implemented. Shared rows
come from ../types.lsrk. Each invocation borrows one immutable plan generation.
Data owns private drafts until success. The caller discards the whole scratch
prefix on a negative length. Strings are UTF-8, lengths and indexes u32,
byte totals u64. Optional handles start at one.

| Rust item (under app_data) | K destination | State and transfer |
|---|---|---|
| MODULE, WASM_DIGEST | WEB_DATA_MODULE, WEB_DATA_WASM_DIGEST | Static byte strings |
| Input::TypeScript, Input::Wasm | WebAppInput tags 0, 1 | Data transfers inputs and module or digest to publication |
| specialize | web_data_specialize | Data selects the carrier and replaces the plan only after validation |
| esm::Inputs | WebSpan rows for names and bytes | Data owns the file map until transfer |
| esm::AppModule and asset_path, exports, local_imports | WebAppModule source, exports, imports | Data owns paths, export set and linked assets |
| esm::AppModule::attach | web_data_attach | Transfer assets and extended exports into facts once |
| esm::AppModule::enabled, esm::enabled | web_data_enabled | Read path and export presence |
| esm::AppModule::has_source, esm::resource | web_data_has_source, web_data_resource | Query the frozen export set |
| esm::read_module, esm::prepare | web_data_read_module, web_data_prepare | Data owns import queue, input limits, linked bytes and hashes. Host performs file operations |
| esm::encode_arg, esm::source_arguments, esm::arguments | web_data_encode_arg, web_data_source_arguments, web_data_arguments | Data owns argument expression bytes using borrowed type rows |
| esm::page_calls, esm::resource_row | web_data_page_calls, web_data_resource_row | Data selects deferred calls and writes rows |
| esm::runtime, esm::wire, esm::wire_route_gates | web_data_runtime, web_data_wire, web_data_wire_route_gates | Data owns dispatcher and hook bytes |
| esm::admit_resources | web_data_admit_resources | Data sequences checks on source family rows |
| rust::specialize | web_data_rust_specialize | Data owns evaluator protocol and diagnostic. Host owns child process |
| rust_plan::Refusal (RustBakeRefusal), id, detail, source | WebRustBakeRefusal with the same fields | Diagnostic strings belong to the attempt |
| Refusal::new, Refusal::at | web_data_refusal_new, web_data_refusal_at | Create refusal and attach source |
| rust_plan::Entry (RustBakeEntry), Entry::new | WebRustBakeEntry, web_rust_bake_entry_new | Facts lends indexes. Data selects known resources, ordered reads and unique names |
| Entry::names | web_rust_bake_entry_names | Borrow selected source set |
| Entry::evaluate | web_rust_bake_entry_evaluate | Data owns request identity, answer cache, order checks and first failure within one bake |
| Entry::fold | web_rust_bake_entry_fold | Data owns resource remapping and folded code before publication |
| types::SKIPPED, types::check | WEB_DATA_SKIPPED, web_data_types_check | Data owns signature outcome, location and diagnostic. Host runs checker |

Rust test-only Work, HomeAnswers and fixture helpers remain with the tests.
Use the port environment with RUST_TREE pointing to the pinned reference.
Run ./check.sh for verification or ./check.sh bench for paired samples.
