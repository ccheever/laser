# JavaScript Intl collator

K interface for js/intl-collator. K entries use the jc_ prefix. See coverage.csv for implemented scope.

| Rust public item | K representation or entry | Ownership |
|---|---|---|
| CollatorSensitivity (Base, Accent, Case, Variant) | sensitivity tags 0..3 | Caller value |
| CollatorOptions, Default, sensitivity, numeric | options, default_options | Caller value. K defaults to Variant without numeric ordering |
| CollatorCatalogue, from_postcard | open | K validates provider bytes. Session retains immutable data |
| formatter_builds, cache_len | builds, length | K counts successful misses and live slots |
| compare | compare | K canonicalizes keys, builds before FIFO eviction and compares UTF-8 operands. Session releases all slots on drop |

## Reproduction

Run `./check.sh build` with LASER and LASER_LEAN_CHECK set to build native and Wasm K without RUST_TREE. For the full comparison set RUST_TREE to the pinned Exact3 workspace and run `./check.sh`. The shared driver reads K_PIN or LASER_PIN and EXACT3_PIN from the environment, records the compiler digest and rustc version, and stages Cargo under CARGO_TARGET_DIR. Set that directory and LASER_CACHE_DIR to writable scratch space outside the checkout. The driver compares committed fixtures read-only and writes fresh evidence to `$CARGO_TARGET_DIR/k-intl-collator/evidence.json`. Use `./check.sh bench` for seven alternating release pairs and combined process peak RSS. Discard unpublished state on a trap.

The full check compares the K vectors with the stock Rust fixtures and runs the original Rust tests through ordinary bindings. It then builds a separate audit executable. For every adapter entry and trace, one run skips the entry and must reduce the associated K call count and change the trace. A second changes an answer after K runs and must change the trace. A third keeps that change and substitutes the stock result for just that method. The unchanged reference trace then violates the second check. See `entry_cases` in the evidence for the selected method, symbol and trace digests.

The runner stages only the writable packages, links unchanged workspace members and reuses Cargo dependencies inside one crate's scratch directory. It caches the stock vectors and entry traces by executable and input digest. It rebuilds the K targets with Lean and runs the differential, mutations and integration on each invocation. It prints each matching base snapshot and requires byte equality with the newest. With Git history available, run `python3 ../api/oracle/sweep.py` here to check the separate historical kmutate logs against their recorded revisions, dependencies and compiler pins.

The shared harness in `js/api/oracle` uses 690 Python lines across check, integration, batch, assets, bypass and substitute. The sweep verifier adds 31 Python lines. Wasm replay uses 11 Node lines. Each Rust adapter also uses the shared 45-line diagnostic helper. Counts exclude generated bindings, retained declarations and unmodified Rust tests.

The Rust harness has 236 vector lines, 428 native comparison lines, 367 generated comparison lines, 36 entry trace lines and 41 benchmark lines. It also uses the 461-line locale generator from ../intl-pack/oracle. The Rust adapter has 154 lines. The overflow probe adds 30 Rust lines.

The jc_ functions receive all storage from the caller. jc_open validates bytes and creates the payload index. Preserve both unchanged with state (836 zeroed u32 words) and keys (bytes). jc_prepare validates the tag and returns a slot for immediate use by jc_compare. With well-formed storage, status 7 asks for more key space. Status 1 through 4 reports a locale error, 8 through 16 identify missing markers, 900 through 908 signal a postcard error, 910 through 918 identify an unavailable data identifier and 920 or 924 indicate invalid reordering or diacritic table lengths. jc_missing formats the provider errors. Slots range from 20 through 851. Relend a larger copy of the key storage on status 7. All slices are borrowed only during a call. The native bridge uses jc_prepare_host. When an insertion would wrap the u64 build count it returns 1024 plus the slot. The adapter applies the host overflow check. K commits zero through jc_rollover only if that check returns. Direct jc_prepare wraps as in release Rust. jc_compare returns 1 for less, 2 for equal, 3 for greater or 4 for invalid input or capacity. For borrowed Rust strings jc_attempt reports 5, 6 or 7 when the scalar buffer, left weights or right weights need to grow. The adapter retries without another cache lookup. The adapter owns the physical Vec allocations including temporary characters and weights. K controls indexing, FIFO compaction, publication, UTF-8 decoding, decomposition and weight comparison. See research.md for corpus limits. The check uses the common Python and Node drivers in ../api/oracle. The local harness adds 61 lines of Python for the reduced fixture, 64 lines of JavaScript for replay and 17 lines of Python for adapter installation and overflow checks.

The test-only helpers occupy 272 lines. The boundary suite adds 477 K lines and the mutation runner uses 42 Python lines. It also joins 121 lines of private K tests for capacity, trie records, class ordering, expansions and comparison levels. The separate exploratory programs use 689 Rust lines, 28 K lines and 33 Python lines. The inline invalid-header test is included in the source row. The repro directory contains the malformed postcard reproduction and three extended differential runs.

After the full check, run `python3 repro/probe.py scale` with the same CARGO_TARGET_DIR to compare long mark runs and CJK strings. The scalar workspace may use a second copy of one disordered run for stable sorting.

The following commands run each file against the relevant committed vectors. The driver joins whole K test functions and their transitive dependencies from the mutation copy. Use an isolated TMPDIR outside the checkout.

```sh
for f in types blob cache context elements errors key numeric trie
do
  kmutate --timeout 90 "$f.lsrk" --root . --run "python3 oracle/mutate.py $f"
done
```
