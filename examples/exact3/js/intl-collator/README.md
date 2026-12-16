# JavaScript Intl collator

K interface for js/intl-collator. K entries use the jc_ prefix. See coverage.csv for implemented scope.

| Rust public item | K representation or entry | Ownership |
|---|---|---|
| CollatorSensitivity (Base, Accent, Case, Variant) | sensitivity tags 0..3 | Caller value |
| CollatorOptions, Default, sensitivity, numeric | options, default_options | Caller value. K defaults to Variant without numeric ordering |
| CollatorCatalogue, from_postcard | open | K validates and indexes bytes. K retains the index. Host lends immutable provider bytes and temporary buffers |
| formatter_builds, cache_len | builds, length | K counts successful misses and live slots |
| compare | JcCatalogue.turn, jc_compare | K canonicalizes keys, builds before FIFO eviction and compares UTF-8 operands. Session releases all slots on drop |

## Reproduction

Run `./check.sh build` with LASER and LASER_LEAN_CHECK set to build native and Wasm K without RUST_TREE. For the full comparison set RUST_TREE to the pinned Exact3 workspace and run `./check.sh`. The shared driver reads K_PIN or LASER_PIN and EXACT3_PIN from the environment, records the compiler digest and rustc version, and stages Cargo under CARGO_TARGET_DIR. Set that directory and LASER_CACHE_DIR to writable scratch space outside the checkout. The driver compares committed fixtures read-only and writes fresh evidence to `$CARGO_TARGET_DIR/k-intl-collator/evidence.json`. Use `./check.sh bench` for seven alternating release pairs and combined process peak RSS. Discard unpublished state on a trap.

The full check compares the K vectors with the stock Rust fixtures and runs the original Rust tests through ordinary bindings. It then builds a separate audit executable. For every adapter entry and trace, one run skips the entry and must reduce the associated K call count and change the trace. A second changes an answer after K runs and must change the trace. A third keeps that change and substitutes the stock result for just that method. The unchanged reference trace then violates the second check. See `entry_cases` in the evidence for the selected method, symbol and trace digests.

The runner stages only the writable packages, links unchanged workspace members and reuses Cargo dependencies inside one crate's scratch directory. It caches the stock vectors and entry traces by executable and input digest. It rebuilds the K targets with Lean and runs the differential, mutations and integration on each invocation. It prints each matching base snapshot and requires byte equality with the newest. With Git history available, run `python3 ../api/oracle/sweep.py` here to check the separate historical kmutate logs against their recorded revisions, dependencies and compiler pins.

The shared harness in `js/api/oracle` uses 739 Python lines across check, integration, batch, assets, bypass and substitute. The history and checkout sweep verifiers add 89 Python lines. Wasm replay uses 11 Node lines. Each Rust adapter also uses the shared 45-line diagnostic helper. Counts exclude generated bindings, retained declarations and unmodified Rust tests.

The Rust harness has 236 vector lines, 428 native comparison lines, 367 generated comparison lines, 36 entry trace lines and 41 benchmark lines. It also uses the 461-line locale generator from ../intl-pack/oracle. The Rust adapter has 112 lines. The overflow probe adds 29 Rust lines.

The native binding creates one JcCatalogue. Its open method validates and indexes the borrowed provider, returning status 7 and an exact size for a short index loan. The adapter retains the immutable bytes and lends reusable scratch. K stores the index in its own arena, clears the original scratch and rewrites it on every turn. A test poisons the scratch before use. The owner holds the FIFO, canonical key bytes, retained formatter rows, counter and pending operation. A fresh turn looks up the locale, builds and inserts on a miss, and compares. Values 1 to 3 indicate less, equal and greater. Values 5 to 7 identify the temporary scalar, left or right buffer to relend at the length returned by size. A resumed turn uses the retained slot. Status 8 asks Rust to apply its compiler-selected overflow check after insertion. A normal return permits K to commit zero. An unwind preserves the old count. Errors from preparation are offset by 1024. K renders diagnostics.

Wasm uses jc_open, jc_prepare and jc_compare with caller storage. Preserve the immutable byte and index slices, the 836-word zero-initialized state and key storage between calls. Relend larger keys on status 7 from jc_prepare. Valid slots are 20 through 851. Locale errors use 1 to 4, missing markers 8 to 16, decoder errors 900 to 908 and missing identifiers 910 to 918. Bad reordering and diacritic table lengths use 920 and 924. The portable counter wraps as in release Rust.

The check uses the common Python and Node drivers in ../api/oracle. The local harness adds 61 lines of Python for the reduced fixture, 64 lines of JavaScript for replay and 21 lines of Python for adapter installation and overflow checks.

The test-only helpers occupy 272 lines. The boundary suite adds 477 K lines and the mutation runner uses 42 Python lines. It also joins 121 lines of private K tests for capacity, trie records, class ordering, expansions and comparison levels. The separate exploratory programs use 689 Rust lines, 28 K lines and 33 Python lines. The inline invalid-header test is included in the source row. The owner-field loan in repro/borrow.lsrk fails with LSR1003 on compiler 3214567e. The repro directory also contains the malformed postcard reproduction and three extended differential runs.

After the full check, run `python3 repro/probe.py scale` with the same CARGO_TARGET_DIR to compare long mark runs and CJK strings. The scalar workspace may use a second copy of one disordered run for stable sorting.

The full check verifies mutation-inputs.json against the current sources, fixtures, logs and compiler pin records. To repeat the catalogue sweep run `kmutate catalogue.lsrk --root . --fast 'python3 oracle/catalogue.py fast' --run 'python3 oracle/catalogue.py' --timeout 90 --max 40 --jobs 2`. The 17-line runner uses the stock compact provider. The full stage runs the same cases across three arms.
