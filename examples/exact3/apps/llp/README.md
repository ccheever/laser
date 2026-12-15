# llp in Laser K

Target interface at the Exact3 pin. See coverage.csv for what is implemented and verified.

| Rust surface | K counterpart and owner |
|---|---|
| corpus::Entry (id, number, number_lower, sort_key, title, title_lower, path, kind, status, depth, body, body_lower) | llp_entry owns header ranges, numeric sort components and folded fields |
| corpus::discover_default_root, parse_llp_number, scan_corpus, count_ci | llp_directory, llp_append, llp_root, llp_number, llp_scan, llp_count. Host supplies directory and file completions |
| LlpReader::starting_at, CallHandler::call | llp_reader, llp_start, llp_request, llp_probe, llp_locate, llp_index and llp_page own dispatch tags, cache slots, index, page, marks, outline and links. Host stores start path and scan results |
| terminal_contract_path, terminal_links | host path and generated module. Cargo build and interactive main are host boundaries |

Calls borrow inputs synchronously. A caller lends storage, publishes only successful
output and discards unpublished work on a trap. The host owns OS handles and closes them.
Indices are u32 and portable byte totals are u64.

Set RUST_TREE to the pinned workspace and supply LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR. Run ./check.sh for evidence or
./check.sh bench for raw paired samples. Run ./check.sh build to build K
without RUST_TREE. The integration gate additionally uses Cargo, rustup,
Python 3 and Node.js. The generated inputs are in oracle/vectors.txt.

## Scaffolding

The adapter stores directory scan results and supplies path components,
filesystem operations and Markdown segment conversion. K assigns corpus
slots and orders the entries. See research.md for the remaining host work.

The Rust reference and benchmark total 375 lines. The adapter totals 639 Rust
lines. The shell, Python, Node and K test helpers total 522 lines. All of
these counts exclude generated vectors and bindings.

## Mutation replay

Run the following from the crate root for each implementation file,
substituting its name for FILE. The command builds the joined K and runs
the committed vectors and private tests in the temporary copy. The full
check also regenerates the vectors and runs three native arms.

```sh
kmutate FILE.lsrk --root . --run 'python3 oracle/replay.py' --out "$TMPDIR/FILE.tsv"
```

Original samples are kept under oracle/kmutate. To reapply the sampled
survivors and timeouts with the expanded tests, run
`python3 oracle/recheck.py oracle/kmutate/*.tsv`. The script requires the
same kmutate seed and tool. A Node time limit bounds a nonterminating
mutant separately from compilation. Read mutation-survivors.tsv where
present for equivalent changes.

For the partial library files blocks, lib, reader, wire, the samples use
`--max 6`. The complete source files use the default limit of 40.
