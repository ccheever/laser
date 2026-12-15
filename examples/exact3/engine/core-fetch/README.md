# exact-core-fetch in Laser K

Experimental interface for Exact3 fa6a2bcc. See coverage.csv for what runs.
Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired
optimized URL normalization samples with identical input and output checks.

## Public interface and ownership

The host lends plan rows, UTF-8 metadata, raw reply bytes and held values
for a synchronous call. K controls the projection, its scratch allocations,
work counters, budget, identity decisions and publication. The adapter
materializes published results as Exact3 values, cloning the designated
held allocations. No loan survives a call. On capacity refusal discard the
unpublished prefix and retry with more space. On a trap discard everything.

| Rust | K counterpart | State and release |
|---|---|---|
| FETCHES, FAILURE_RECORDS | fetch_request, fetch_select, fetch_failure | static callback wiring in Rust, K owns each call |
| with_pages | fetch_page with report flag | callback selected by presence of failure hook |
| listing | fetch_listed with reply callback | caller retains hook and plan |
| listed | fetch_listed | K records shared rows, places and remap runs, host supplies asks callback |
| decode | fetch_select converted | K reader and held references |
| decode_bound, decode_bound_flat | fetch_select spelled | K retains exact numeric text and first mismatch |
| decode_bound_mapped | fetch_select mapped | K owns field paths, slots and overwritten values |
| Counts (bytes, numbers, values, built, copied, converted, link_fields, link_bytes, kind_inspections) | FetchWork and result counters | K accumulates per call, Rust exposes cfg fields |
| MappedFieldFailure (row, slot, expected, actual) | FetchWork diagnostic | K chooses row, slot and kinds |
| PageReply (body, headers, first_url, current_url) | fetch_select inputs and fetch_link | immutable loans |
| DecodedPage, NextRequest (token, url) | fetch_cursor, fetch_link output | K publishes rows before continuation |
| PageFailure (Rows, CursorShape, Link, CrossOriginNext, InvalidRequestUrl) | tagged fetch_select and fetch_link status | K chooses failure and payload |
| decode_bound_paged, decode_bound_paged_spelled | fetch_select with paging, mapped or spelled | K owns joint cursor traversal |
| normalized_request_url | fetch_normalize | K writes a canonical HTTP(S) URL or refuses |

The oracle and adapter are scaffolding and earn no coverage.
