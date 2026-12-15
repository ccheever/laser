# JavaScript Intl collator

K interface for js/intl-collator. K entries use the jc_ prefix. See coverage.csv for implemented scope.

| Rust public item | K representation or entry | Ownership |
|---|---|---|
| CollatorSensitivity (Base, Accent, Case, Variant) | sensitivity tags 0..3 | Caller value |
| CollatorOptions, Default, sensitivity, numeric | options, default_options | Caller value. K defaults to Variant without numeric ordering |
| CollatorCatalogue, from_postcard | open | K validates provider bytes. Session retains immutable data |
| formatter_builds, cache_len | builds, length | K counts successful misses and live slots |
| compare | compare | K canonicalizes keys, builds before FIFO eviction and compares UTF-8 operands. Session releases all slots on drop |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Run `./check.sh bench` for alternating release pairs with matched answers and process peak RSS. Discard all unpublished state on a trap. Oracle and adapter are scaffolding (159 Rust vector lines, 300 native comparison lines, 41 benchmark lines and 111 adapter lines).

The jc_ functions receive all storage from the caller. jc_open validates bytes and creates the payload index. Preserve both unchanged with state (836 zeroed u32 words) and keys (bytes). jc_prepare validates the tag and returns a slot for immediate use by jc_compare. With well-formed storage, status 7 asks for more key space. Status 1 through 4 reports a locale error, 8 through 16 identify missing markers, 900 through 908 signal a postcard error, 910 through 918 identify an unavailable data identifier and 920 or 924 indicate invalid reordering or diacritic table lengths. jc_missing formats the provider errors. Slots range from 20 through 851. Relend a larger copy of the key storage on status 7. All slices are borrowed only during a call. jc_compare returns 1 for less, 2 for equal, 3 for greater or 4 for invalid input or capacity. The adapter owns the physical Vec allocations including temporary characters and weights. K controls indexing, FIFO compaction, publication, UTF-8 decoding, decomposition and weight comparison. See research.md for corpus limits. The check uses the common Python and Node drivers in ../api/oracle. The local harness adds 61 lines of Python for the reduced fixture, 49 lines of JavaScript for replay and 4 lines of Python for adapter installation.

The test-only helpers occupy 57 lines. The boundary suite adds 501 K lines and the mutation runner uses 41 Python lines. The separate exploratory programs use 645 Rust lines, 28 K lines and 32 Python lines. The inline invalid-header test is included in the source row. The repro directory contains the malformed postcard reproduction and three extended differential runs.

The following commands run each file against the relevant committed vectors. The driver joins whole K test functions and their transitive dependencies from the mutation copy. Use an isolated TMPDIR outside the checkout.

```sh
for f in types blob cache context elements errors key numeric trie
do
  kmutate "$f.lsrk" --root . --run "python3 oracle/mutate.py $f"
done
```
