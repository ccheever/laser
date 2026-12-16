# Exact3 JS Intl

Experimental Laser K port of `exact-js-intl-catalogue`. All public operations
have K entry points. [Coverage](coverage.csv) records `blob.rs` and `lib.rs`
complete and `catalogue.rs` partial, all at rung 3. The partial row names the
inputs K still refuses where ICU formats them. The native Rust interface calls
K for the public operations.
The [audit response](AUDIT-RESPONSE.md) maps each finding to a regression
test. See [research](research.md) for measurements and remaining risks.

## Reproduce

Use the pinned compiler and Lean checker in `LASER` and `LASER_LEAN_CHECK`,
with writable `LASER_CACHE_DIR` and `CARGO_TARGET_DIR`. Set `RUST_TREE` to the
Exact3 checkout for reference runs. Set `K_PIN` or `LASER_PIN` to the
compiler commit. Supply `EXACT3_PIN` for a Rust tree without Git metadata.
Use Rust 1.100.1, an offline Cargo registry, Python 3.9+, Clang, a Wasm
linker and Node. The linker may come from the Rust sysroot.
The K build alone needs no Exact3 checkout.

```sh
./check.sh k
./check.sh
./check.sh bench
./oracle/sweep.sh
```

The commands use `$CARGO_TARGET_DIR/intl-check` (`$WORK` in [evidence](evidence.json)).
The default run regenerates both vector files under `$WORK`, compares
them byte for byte against the committed answers,
verifies and builds K with Lean, runs all three Laser test arms, rejects
seeded source mutations, builds and executes Wasm under Node, and tests the
Rust interface with the crate and its collator dependent. Native consumers
compare public results, calendar traces and generated cases with Rust.
[The domain example](oracle/domain.rs) adds 300,000 generated cases on
pruned data and 100,000 on calendar data, split equally between numbers
and dates. Date cases also compare option validation. The generator cycles
through all 597 zone names and samples historical offsets, region and
subdivision preferences, numbering systems and compact rounding boundaries.
It also flips each bit and truncates each fallback table at every boundary.
The check stores both output streams in the work directory and reports
the first differing line with its arguments.

The provider stage mutates the real assets into one million provider
blobs (seed `b10b5eed0006c0de`; set `INTL_SEED` and `INTL_CASES` in
[the generator](oracle/providers.rs) for others). It truncates, overwrites
bytes, inserts varints and deletes spans. It compares `from_bytes`,
`from_postcard` (Ok or the exact refusal text) and every public call on
each opened catalogue between the reference crate and the K-backed crate.
It then replays the cases in `oracle/provider-cases.txt` against Rust's
committed answers.

The two grammar consumers use the same seed and compare each response
via a pipe. Both parse one million tags and one million EXICU02 inputs,
including refusals. The runner also checks an instrumented adapter against
the unchanged public trace, then bypasses one public entry at a time.
Each bypass must change that trace or fail the consumer. The runner
writes `$WORK/evidence.json` after the comparisons succeed. It leaves the
checkout untouched. Review and copy that file to update the tracked report.
Cargo runs offline and locked with its own target under `$WORK`.
The separate benchmark checks identical owned output before measuring paired
batches of 20,000 conversions. [Research](research.md) records the results.

The mutation sweep builds a checked Pilot driver from this Laser checkout,
then runs `kmutate` in separate copies of this directory. Each copy joins
its own implementation and replays both committed Rust vector sets and
the K boundary tests. Vendored files also run the snapshot helper tests
in `oracle/vendor-tests.lsrk`. The compact sweep adds a direct ABI
test for an out-of-range style in `oracle/compact-tests.lsrk`.
The default sample is 40 changes per file
where available, with seed 1. See `$CARGO_TARGET_DIR/intl-mutations` for
the TSV output. With `INTL_CORPUS=1` after a full check, each fault the
vectors accept also replays the committed provider cases against a K-backed
build (`oracle/corpus.sh`). The tool returns nonzero if any mutation survives.
See the [per-file counts](oracle/mutation-counts.tsv) and the
[explanation for each survivor](mutation-survivors.tsv).

## Public interface

Names beginning with `intl_` refer to K functions. Enum ordinals follow the
Rust declaration order except where indicated. The wire cursor and marker records
live in `blob.lsrk`. The source order in `oracle/mutate.py` joins the modules
for each build. The format build includes the entire implementation.

| Rust item | K counterpart and ownership |
|---|---|
| lib.rs modules blob and catalogue, all reexports | The functions and encodings below share the provider and session. No extra state. |
| BlobBuilder, Default, new | `intl_init` creates a ten-byte empty EXICU02 snapshot. |
| register_marker, insert_entry | `intl_insert` with insert false or true. K orders entries, preserves the first singleton flag and first supplied checksum, interns payloads and replaces equal keys. |
| finish | Transfer the snapshot from `intl_init` or the last successful `intl_insert`. An earlier failed edit is reported here. |
| PostcardBlobProvider, from_bytes | `intl_decode` validates the wire format and computes the index size, then fills the index on a second call. Keep it paired with the same immutable bytes. |
| marker_count, unique_payload_count | K writes the distinct marker and physical payload counts to index words 1 and 0. |
| marker_byte_breakdown | `intl_breakdown` and `intl_hash_text` compute rows, byte totals, order and hex labels. Ties have unspecified order in Rust. |
| DynamicDataProvider<BufferMarker>::load_data | `intl_load` resolves requests and fallback into a 64-byte locale buffer and four u64 words for offset, length, flags and checksum. The caller copies the selected payload. |
| MAX_FORMATTER_CACHE_ENTRIES | `INTL_CAP` is 64 per category. |
| NumberStyle (Decimal, Percent, Currency with code and display) | Style occupies bits 0 and 1. Currency code is borrowed UTF-8. K validates and uppercases it. |
| NumberNotation (Standard, CompactShort, CompactLong), Default | `intl_default(false)` supplies bits 2 and 3. Zero selects Standard. |
| CurrencyDisplay (Symbol, NarrowSymbol, Code) | Bits 4 and 5. |
| NumberOptions, Default, style, notation, use_grouping, min_fraction_digits, max_fraction_digits | `intl_default(false)`, `intl_equal`, `intl_fractions`. Grouping is bit 6. Precision starts at bits 8 and 24 with 256 for absent. K excludes precision from cache identity. |
| StyleLength (Full, Long, Medium, Short) | Values 1 through 4. Zero denotes absence. |
| DateTimeOptions, Default, date_style, time_style, time_zone | `intl_default(true)` selects Medium date alone. `intl_local` takes both style codes, zone presence and borrowed zone name. |
| PluralKind (Cardinal, Ordinal) | Kind 0 or 1. |
| ListKind (Conjunction, Disjunction, Unit), ListWidth (Long, Short, Narrow) | Kind plus four times width. |
| RelativeUnit (Second, Minute, Hour, Day, Week, Month, Quarter, Year), RelativeWidth (Long, Short, Narrow), RelativeNumeric (Always, Auto) | Three times unit plus width plus 24 times numeric mode. |
| IntlCatalogue, from_postcard, provider | `intl_decode` then `intl_open`. K validates IANA data, its checksum presence and case data and initializes the session. The provider accessor borrows the same byte and index pair. |
| formatter_builds, cache_len | K maintains state word 0 for successful builds and words 1 through 5 for numbers, dates, plurals, lists and relatives. |
| validate_locale | `intl_parse` and `intl_locale` parse subtags and write the canonical key. |
| validate_number_options, validate_plural_options, validate_list_options | `intl_ensure` warms categories 0, 2 and 3. K looks up or builds a plan and returns its live row. |
| validate_datetime_options, format_datetime | `intl_local` supplies the static zones to `intl_datetime` in category 1. It checks the time zone before warming the cache. Rendering resolves transitions, calendars, patterns, fields and localized names in K. |
| format_number | `intl_call` category 0 uses `intl_scaled`, `intl_number`, `intl_compact` and `intl_currency`. |
| select_plural | `intl_call` category 2 runs `intl_plural` and returns a category ordinal. |
| format_list | `intl_call` category 3 passes concatenated bytes and cumulative end offsets to `intl_list`. |
| format_relative_time | `intl_call` category 4 interpolates the selected pattern in `intl_relative`. |
| to_locale_upper_case, to_locale_lower_case | `intl_case` reads the CaseMap range with the upper flag set or cleared. |

## Storage, failure and boundaries

The host allocates and releases backing buffers and Rust result objects.
K owns the layout, logical allocation, compaction, publication and eviction.
Keep the 5,128 u64 state words opaque between calls. Word 6 tracks key bytes
in use. Five FIFOs of 64 rows each occupy 16 words per row. The final word
holds the case data range. Lend K a scratch byte per tag byte and key storage
for the used prefix plus the new tag length. The adapter grows this storage
before a call. A hit preserves FIFO order. Failed plan construction leaves
occupancy and counters unchanged. A rendering refusal can leave a warmed
cache. Consume output only on success and discard unpublished work on a trap.

Text is UTF-8, binary64 inputs use raw u64 bits, and slice lengths and offsets
are u32. The adapter uses `intl_extent` before lending variable-sized host
inputs, accumulating list bytes or growing the key pool. It checks each list
end before conversion. The generated bindings also check slice widths.
Builder edits have no public error return, so the first refusal persists until
`finish`. Operations return status or signed length. For number, relative, list and
date formatting, lend a destination and three disjoint mutable byte slices
of the same capacity. On -1 use `intl_grow` to size the next attempt, with
zero indicating exhaustion. A retry can reuse the published plan. The
660-byte digit arrays hold bounded binary64 intermediates. K checks the
selected formatter data before publication. A marker failure encodes the
32-bit marker hash below -2^32 for deserialization or -2^33 for absence.
Unknown zones take precedence over timestamp range errors. Chrono's
UTC timestamp check precedes conversion to local civil time. An ISO
year outside -9999 through 9999 gives `-1000000 - year` before locale
validation and cache publication. The adapter reconstructs the signed
year in the ICU diagnostic. Malformed tables outside the comparison
set can still differ from ICU4X.

The adapter keeps Rust declarations, ABI conversion, storage, error text
and typed provider responses. The packer supplies immutable oracle assets.
K stores 597 IANA names and their transitions in `vendor/chrono_tz.lsrk`.
The fixture generator reads this table for small subsets. No host formatter,
clock or cache runs in the K path. The four [base snapshot 007](vendor/base/)
files are copied unchanged. The runner compares them to the latest
published snapshot before building. It inlines the fields declaration
once when combining the files into a single K compilation unit.

## Line accounting

The three Rust sources total 1,590 lines by `wc -l`. The four catalogue
tests are inline. There are no standalone Rust test files for this crate.

Local K implementation files total 4,799 lines. The base snapshot has
885 lines and the static transition data occupies 3 lines. Scaffolding
includes 5,027 lines of Rust harnesses, vector generator and Pilot driver,
857 lines of Rust adapter and ABI code, 643 lines of Python, 35 lines of C
for memory accounting, 115 shell lines, 11 JavaScript lines, 1,333 lines of
K boundary tests and 64 lines of compact and snapshot helper tests. These
totals exclude manifests, locks, generated bindings, vectors and
mutation data.
