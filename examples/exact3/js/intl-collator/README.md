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

The full check composes seeded inputs, compares returned values and refusals, and checks thirteen public entry traces against unmodified Rust. In a separate staged build it instruments the generated bindings and bypasses each adapter entry in turn. Both the trace and the corresponding K call count must change. For each trace, the driver also changes individual results after the actual K call. Ignoring any of these results fails the trace check. The runner compares each vendored base file with snapshot 007 and prints matching snapshot numbers. The normal integration runs first with unmodified tests and uninstrumented bindings.

The Rust harness has 236 vector lines, 428 native comparison lines, 359 generated comparison lines, 36 entry trace lines and 41 benchmark lines. It also uses the 368-line locale generator from ../intl-pack/oracle. The Rust adapter has 146 lines.

The jc_ functions receive all storage from the caller. jc_open validates bytes and creates the payload index. Preserve both unchanged with state (836 zeroed u32 words) and keys (bytes). jc_prepare validates the tag and returns a slot for immediate use by jc_compare. With well-formed storage, status 7 asks for more key space. Status 1 through 4 reports a locale error, 8 through 16 identify missing markers, 900 through 908 signal a postcard error, 910 through 918 identify an unavailable data identifier and 920 or 924 indicate invalid reordering or diacritic table lengths. jc_missing formats the provider errors. Slots range from 20 through 851. Relend a larger copy of the key storage on status 7. All slices are borrowed only during a call. jc_compare returns 1 for less, 2 for equal, 3 for greater or 4 for invalid input or capacity. For borrowed Rust strings jc_attempt reports 5, 6 or 7 when the scalar buffer, left weights or right weights need to grow. The adapter retries without another cache lookup. The adapter owns the physical Vec allocations including temporary characters and weights. K controls indexing, FIFO compaction, publication, UTF-8 decoding, decomposition and weight comparison. See research.md for corpus limits. The check uses the common Python and Node drivers in ../api/oracle. The local harness adds 61 lines of Python for the reduced fixture, 49 lines of JavaScript for replay and 4 lines of Python for adapter installation.

The test-only helpers occupy 272 lines. The boundary suite adds 456 K lines and the mutation runner uses 42 Python lines. It also joins 114 lines of private K tests for capacity, trie records, class ordering, expansions and comparison levels. The separate exploratory programs use 689 Rust lines, 28 K lines and 32 Python lines. The inline invalid-header test is included in the source row. The repro directory contains the malformed postcard reproduction and three extended differential runs.

After the full check, run `python3 repro/probe.py scale` with the same CARGO_TARGET_DIR to compare long mark runs and CJK strings. The scalar workspace may use a second copy of one disordered run for stable sorting.

The following commands run each file against the relevant committed vectors. The driver joins whole K test functions and their transitive dependencies from the mutation copy. Use an isolated TMPDIR outside the checkout.

```sh
for f in types blob cache context elements errors key numeric trie
do
  kmutate --timeout 90 "$f.lsrk" --root . --run "python3 oracle/mutate.py $f"
done
```
