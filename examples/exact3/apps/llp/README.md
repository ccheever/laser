# llp in Laser K

Target interface at the Exact3 pin. See coverage.csv for what is implemented and verified.

| Rust surface | K counterpart and owner |
|---|---|
| corpus::Entry (id, number, number_lower, sort_key, title, title_lower, path, kind, status, depth, body, body_lower) | llp_entry owns header ranges, numeric sort components and folded fields |
| corpus::discover_default_root, parse_llp_number, scan_corpus, count_ci | llp_root, llp_number, llp_scan, llp_count. Host supplies directory and file completions |
| LlpReader::starting_at, CallHandler::call | llp_reader owns start, cached corpus, index, page, marks, outline and links |
| terminal_contract_path, terminal_links | host path and generated module. Cargo build and interactive main are host boundaries |

Calls borrow inputs synchronously. A caller lends storage, publishes only successful
output and discards unpublished work on a trap. The host owns OS handles and closes them.
Indices are u32 and portable byte totals are u64.

Set RUST_TREE to the pinned workspace and supply LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR. Run ./check.sh for evidence or
./check.sh bench for raw paired samples.
The oracle and benchmark contain 171 Rust lines. The adapter contains 499 Rust lines. See research.md for cache and page assembly still in Rust.
