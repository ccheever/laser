# Caltrain application boundary

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Language, Interop  
**Author:** Codex  
**Date:** 2026-12-15

[observed] Measurement vectors from the pinned platform cover Definite, MinContent and MaxContent with Unicode, seeded widths, empty lines, missing runs and unusual float values. K counts scalar starts after base 003 validates the concatenation. The three returned words include the baseline. Pure K tests drive cancellation, failed effects, capacity, revision absence and exact action order. The app adapter checks each actual measurement against the original during integration. The app contract is a frozen copy compared to the pin before linking.

[observed] The K protocol uses four u64 slots for operation, request, total and remaining calls. The adapter holds opaque resources until the requested action consumes them. Failed construction or opening drops unpublished Rust objects. Contract compilation, snapshot baking, engine methods, carrier and scene services are actual Rust dependencies in this experiment. The vendored K interfaces do not yet provide this complete host path. cal_start and cal_step provide the local request interface. No shared type definition changed.

[observed] See [paired measurement](oracle/baseline.txt). The optimized host allocates to coalesce runs in both arms. K also validates UTF-8 and iterates bytes. The integrated engine still uses a Rust host. No application speedup is established.

[inferred] Measure a streaming version over already validated runs before proposing a trusted text type. The current untrusted byte path needs the checks. Retain Rust. There is no language change or panel review in this lane.

[observed] The integrated build also replaces caltrain-data with its unchanged vendored K unit and Rust wire adapter. All ten tests pass with both libraries replaced. The data lane reports unresolved distance precision for arbitrary coordinates. This application suite exercises a seeded corridor. A previous run of the same suite passed with shipping data. Neither constitutes a separate consumer of the caltrain crate.
