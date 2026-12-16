# JavaScript Intl packer

Experimental K interface for js/intl-pack. K entries use the jp_ prefix. See coverage.csv for implemented scope.

| Rust public item | K representation or entry | Ownership |
|---|---|---|
| PackFilter, Default, locales, calendars | start, add and select accept UTF-8 names with separate presence flags | Caller owns inputs, absent means unrestricted |
| pack_base | build with base data | K expands locales, selects calendar groups, interns payloads and writes ordered EXICU02. Offline provider traversal remains Rust |
| pack_collator | build with collation data | Same K builder with distinct marker set and no calendar filter |

Immutable CLDR records belong to the packer. Temporary indexes die at return. Publish caller bytes only on success. A rejected locale reports its original text and parse error.

## Reproduction

Run `./check.sh build` with LASER and LASER_LEAN_CHECK set to build native and Wasm K without RUST_TREE. For the full comparison set RUST_TREE to the pinned Exact3 workspace and run `./check.sh`. The shared driver reads K_PIN or LASER_PIN and EXACT3_PIN from the environment, records the compiler digest and rustc version, and stages Cargo under CARGO_TARGET_DIR. Set that directory and LASER_CACHE_DIR to writable scratch space outside the checkout. The driver compares committed fixtures read-only and writes fresh evidence to `$CARGO_TARGET_DIR/k-intl-pack/evidence.json`. Use `./check.sh bench` for seven alternating release pairs and combined process peak RSS. Discard unpublished state on a trap.

The full check compares the K vectors with the stock Rust fixtures and runs the original Rust tests through ordinary bindings. It then builds a separate audit executable. For every adapter entry and trace, one run skips the entry and must reduce the associated K call count and change the trace. A second changes an answer after K runs and must change the trace. A third keeps that change and substitutes the stock result for just that method. The unchanged reference trace then violates the second check. See `entry_cases` in the evidence for the selected method, symbol and trace digests.

The runner stages only the writable packages, links unchanged workspace members and reuses Cargo dependencies inside one crate's scratch directory. It caches the stock vectors and entry traces by executable and input digest. It rebuilds the K targets with Lean and runs the differential, mutations and integration on each invocation. It prints each matching base snapshot and requires byte equality with the newest. With Git history available, run `python3 ../api/oracle/sweep.py` here to check the separate historical kmutate logs against their recorded revisions, dependencies and compiler pins.

The shared harness in `js/api/oracle` uses 690 Python lines across check, integration, batch, assets, bypass and substitute. The sweep verifier adds 31 Python lines. Wasm replay uses 11 Node lines. Each Rust adapter also uses the shared 45-line diagnostic helper. Counts exclude generated bindings, retained declarations and unmodified Rust tests.

The Rust harness has 314 vector lines, 201 native comparison lines, 126 generated comparison lines, 461 shared locale generator lines, 50 entry trace lines and 34 benchmark lines. The adapter has 53 Rust lines. The offline provider export uses 201 Rust lines for provider traversal and 118 Rust lines for the layout harness.

jp_start initializes a caller-owned locale bitmap with the root and supplies the calendar mask. jp_add extends the closure. jp_select accumulates flags. jp_locale_error writes the diagnostic for a failed tag. jp_build uses the supplied filter, with all=true for an absent locale list. The adapter lends the input names in order and returns the first failure. Inputs to the native Rust surface are str. Discard the bitmap on failure. jp_workspace reports the number of locale flags, the number of provider records and an output bound for each catalogue. The adapter lends one ID per record and twice that many words for hash probing and sorting. The directory header supplies the marker count. The common drivers live in ../api/oracle. The local harness also includes 51 lines of Python for export, one line for adapter installation and 62 lines of JavaScript for replay.

The K data files contain ICU4X 2.4 provider records from the pinned dependencies. oracle/freeze.py and oracle/data.py document the one-time export. The standalone build needs neither exporter. The full check reruns the export in scratch and compares both generated files. Rust visits the provider types with serde. K reads the resulting typed records in traversal order, preserves duplicates, constructs the shared key pools, builds the record banks and directories, and writes the fallback view. Python checks the seven buffer digests and quotes bytes as K literals. K writes both the inner postcard payloads and the outer catalogue at runtime. See research.md for limitations.

The mutation logs and the compiler used for each file are listed in mutation-pins.tsv. For mutation testing, first run check.sh to populate the full Rust fixtures under CARGO_TARGET_DIR. The mutation driver uses 88 Python lines. It reads committed tests and byte digests from the copy. Private K helpers and boundary checks add 189 lines. The pack mutation replay also checks a 56-marker directory with the lowest key disabled and a duplicate-key directory. The tag replay retains the ordinary vectors and tests a second copy with a cursor invariant. Every separator advance must consume an actual hyphen. This detects a final-byte overrun that would otherwise become visible only at u32::MAX.

```sh
for f in pack tags locale entry tables baked
do
  kmutate --timeout 300 "$f.lsrk" --root . --run "python3 oracle/mutate.py $f"
done
kmutate --timeout 90 layout.lsrk --root . --run 'python3 oracle/layout.py'
```
