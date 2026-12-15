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

The full check composes seeded inputs, compares returned values and refusals, and checks thirteen public entry traces against unmodified Rust. In a separate staged build it instruments the generated bindings and bypasses each adapter entry in turn. Both the trace and the corresponding K call count must change. For each trace, the driver also changes individual results after the actual K call. Ignoring any of these results fails the trace check. The runner compares each vendored base file with snapshot 007 and prints matching snapshot numbers. The normal integration runs first with unmodified tests and uninstrumented bindings.

The Rust harness has 252 vector lines, 201 native comparison lines, 118 generated comparison lines, 368 shared locale generator lines, 50 entry trace lines and 34 benchmark lines. The adapter has 54 Rust lines. The offline provider export uses 199 Rust lines.

jp_start initializes a caller-owned locale bitmap with the root and supplies the calendar mask. jp_add extends the closure. jp_select accumulates flags. jp_locale_error writes the diagnostic for a failed tag. jp_build uses the supplied filter, with all=true for an absent locale list. The adapter lends the input names in order and returns the first failure. Inputs to the native Rust surface are str. Discard the bitmap on failure. jp_workspace reports the number of locale flags, the number of provider records and an output bound for each catalogue. The adapter lends one ID per record and twice that many words for hash probing and sorting. The directory header supplies the marker count. The common drivers live in ../api/oracle. The local harness also includes 89 lines of Python for export, one line for adapter installation and 47 lines of JavaScript for replay.

The K data files contain ICU4X 2.4 provider records from the pinned dependencies. oracle/freeze.py and oracle/data.py document the one-time export. The standalone build needs neither exporter. The full check reruns the export in scratch and compares both generated files. The Rust exporter walks the provider types and the Python step records the typed fields in traversal order, including duplicates. K writes both the inner postcard payloads and the outer catalogue at runtime. See research.md for limitations.

The mutation logs and the compiler used for each file are listed in mutation-pins.tsv. For mutation testing, first run check.sh to populate the full Rust fixtures under CARGO_TARGET_DIR. The mutation driver uses 88 Python lines. It reads committed tests and byte digests from the copy. Private K helpers and boundary checks add 189 lines. The pack mutation replay also checks a 56-marker directory with the lowest key disabled and a duplicate-key directory. The tag replay retains the ordinary vectors and tests a second copy with a cursor invariant. Every separator advance must consume an actual hyphen. This detects a final-byte overrun that would otherwise become visible only at u32::MAX.

```sh
for f in pack tags locale entry tables baked
do
  kmutate --timeout 300 "$f.lsrk" --root . --run "python3 oracle/mutate.py $f"
done
```
