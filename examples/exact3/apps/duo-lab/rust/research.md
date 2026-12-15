# Duo Lab query generation

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Language, Interop  
**Author:** Codex  
**Date:** 2026-12-15

[observed] The five original tests pass against the K generator, including the independent Bun hashes and the 11,184-draw repeat refusal. The [vectors](oracle/vectors.txt) store whole canonical values, draw counts and error categories from a scratch copy of the original with an extra test. Public queries and reduced sizes share one path. Test-only mutation helpers take the wrapped result directly. A short destination invalidates the scratch prefix and the generator dies with the call. Retry starts from the fixed seed. The Rust adapter converts the private test counter and reconstructs exact_plan::Value. The vendored logic ABI K codec and session owner handle the ten foreign calls. The ABI adapter owns raw pointers and projections. No application generation falls back to Rust.

[observed] Base 003 provides validation and decimal output. The local duo_tag, duo_row and duo_finish implement the fixed plan subset for caller slices because the plan arena exporter requires native storage. Vendored logic ABI supplies labi_word. The integrated build joins the unchanged ABI implementation and its plan helpers. The data seam definitions are frozen reference material. There is no shared K record across modules. Source order joins constants and the implementation, including ABI declarations, for portable builds.

[observed] The [feed baseline](oracle/baseline.txt) measures 50 complete Value publications per sample through the same allocator counter. K uses 408 heap allocations including its adapter versus 3,140 in Rust. Total requested bytes are similar. K retains a 128 KiB staging buffer through decode. The conditional test path uses the same writer as release. A default Wasm stack trapped in the repeat vector. A 1 MiB stack for the replay passed. The production library uses caller storage.

[inferred] A consumer accepting plan bytes directly could avoid decoding. Benchmark that separately before claiming any gain. Keep Rust in place. A checked writer library would address repeated length backpatches without changing the language. The field-name collision is covered by the existing compiler workaround. No new syntax proposal or independent reviews in this lane.
