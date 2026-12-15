# Web picture calls

| Rust | K | Owner |
|---|---|---|
| Shelf, Pictured::pictures | wp_next shelf request | Asset owns Shelf. The game adds producers through the session callback. |
| shelve | wp_next, wp_size, wp_write | K orders input transfer, shelving, wanted lookup and little-endian digest publication. Web owns both buffers. |
| record | wp_next record request | K orders input transfer and record delivery. Session takes the bytes. |
| absent | wp_next health and missing requests | K short circuits on unhealthy sessions. Web retains the refusal. |
| upload | wp_next upload and encode requests | K selects recorded encoding on success. Web owns the frame. |
| bound | wp_next layer request | K requests a development bound. Renderer retains it. |
| export! including arrived, pictures_facts, layer_bound | wp_next, wp_arrived, wp_facts | Macro binds shell symbols. K selects calls and returns asset identity and arrival status. |

Benchmark a missing record report on an empty session.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for alternating optimized pairs with matching outputs. Report raw wall time and process peak RSS without a parity claim. A trap discards unpublished work.
