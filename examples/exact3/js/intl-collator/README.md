# JavaScript Intl collator

Experimental K interface for js/intl-collator. K entries use the jc_ prefix. See coverage.csv for implemented scope.

| Rust public item | K representation or entry | Ownership |
|---|---|---|
| CollatorSensitivity (Base, Accent, Case, Variant) | sensitivity tags 0..3 | Caller value |
| CollatorOptions, Default, sensitivity, numeric | options, default_options | Caller value. K defaults to Variant without numeric ordering |
| CollatorCatalogue, from_postcard | open | K validates provider bytes. Session retains immutable data |
| formatter_builds, cache_len | builds, length | K counts successful misses and live slots |
| compare | compare | K canonicalizes keys, builds before FIFO eviction and compares UTF-8 operands. Session releases all slots on drop |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Run `./check.sh bench` for alternating release pairs with matched answers and process peak RSS. Discard all unpublished state on a trap. Oracle and adapter are scaffolding (initially zero lines).
