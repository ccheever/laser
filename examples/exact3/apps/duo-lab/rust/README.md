# Duo Lab data

| Rust surface | K counterpart and owner |
|---|---|
| DuoData, DataSource::query, answer | duo_query selects the schema and validates requests before publication. Each invocation owns its generator and writes canonical plan bytes into a caller loan. |
| Lcg::index, sentence, paragraph, rng, size | DuoWriter carries state, factor, draw count and next byte. duo_draw advances once per choice. |
| items, document, feed, keyboard_rows | duo_items, duo_document, duo_feed, duo_keyboard write ordered records, IDs and text from K constants. |
| export! exact_logic_stateless, exact_logic_abi | labi_export selects the flags and version |
| exact_logic_create, exact_logic_destroy, exact_logic_alloc, exact_logic_dealloc | Logic ABI session and host pointer ownership. The foreign caller pairs loans and releases. |
| exact_logic_call, exact_logic_output, exact_logic_output_len | Logic ABI dispatch to duo_query. The session retains the last published response. |

The benchmark compares a full feed query including publication as a Value.

This is the target interface. See coverage.csv for verified work. Set RUST_TREE to the pinned Exact3 root and supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run ./check.sh and ./check.sh bench. Compare alternating optimized samples by median paired difference with a repeated Rust control. Keep shipping Rust until a win survives uncertainty on all primary and integrated workloads.
