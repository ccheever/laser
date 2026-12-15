# JavaScript Intl collator

Experimental K interface for js/intl-collator. K entries use the jc_ prefix. See coverage.csv for implemented scope.

| Rust public item | K representation or entry | Ownership |
|---|---|---|
| CollatorSensitivity (Base, Accent, Case, Variant) | sensitivity tags 0..3 | Caller value |
| CollatorOptions, Default, sensitivity, numeric | options, default_options | Caller value. K defaults to Variant without numeric ordering |
| CollatorCatalogue, from_postcard | open | K validates provider bytes. Session retains immutable data |
| formatter_builds, cache_len | builds, length | K counts successful misses and live slots |
| compare | compare | K canonicalizes keys, builds before FIFO eviction and compares UTF-8 operands. Session releases all slots on drop |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Run `./check.sh bench` for alternating release pairs with matched answers and process peak RSS. Discard all unpublished state on a trap. Oracle and adapter are scaffolding (151 Rust vector lines plus 220 native comparison lines and 41 benchmark lines. The adapter has 113 Rust lines).

The jc_ functions receive all storage from the caller. jc_open validates bytes and creates the payload index. Preserve both unchanged with state (836 zeroed u32 words) and keys (bytes). jc_prepare validates the tag and returns a slot for immediate use by jc_compare. With well-formed storage, status 7 asks for more key space. Status 1 through 4 reports a locale error, 6 reports malformed data and 8 through 16 identify missing provider markers. Slots begin at 20. Relend a larger copy. All slices are borrowed only during a call. jc_compare returns 1 for less, 2 for equal, 3 for greater or 4 for invalid input or capacity. The adapter owns the physical Vec allocations including temporary characters and weights. K controls indexing, FIFO compaction, publication, UTF-8 decoding, decomposition and weight comparison. See research.md for unsupported ICU cases. The check uses the common Python and Node drivers in ../api/oracle. The local harness adds 60 lines of Python for the reduced fixture, 49 lines of JavaScript for replay and 4 lines of Python for adapter installation.
