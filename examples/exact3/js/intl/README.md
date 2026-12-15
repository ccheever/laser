# Exact3 JS Intl

Experimental Laser K port of `exact-js-intl-catalogue`. All public operations
have K entry points. [Coverage](coverage.csv) records two complete source
files and one partial file at rung 3. The catalogue still has limits on
ICU payload validation, error fidelity and rendering. Keep shipping Rust.

## Reproduce

From this directory in the js-intl lane, run the following commands in order.

```sh
source /home/ccheever/k-port/lanes/js-intl/lane-env.sh
./check.sh
./check.sh bench
```

The commands share `$LANE_ROOT/scratch/intl` (`$WORK` in [evidence](evidence.json)).
The default run regenerates both vector files from the pinned Rust source,
verifies and builds K with Lean, runs all three Laser test arms, rejects
seeded source mutations, builds and executes Wasm under Node, and tests the
Rust interface with the crate and its collator dependent. Two native consumer
programs compare the reference and adapter outputs byte for byte. The runner
writes evidence after the comparisons succeed. Cargo runs offline and locked.
The separate benchmark checks identical owned output before measuring paired
batches of 20,000 conversions. [Research](research.md) records the results.

## Public interface

Names beginning with `intl_` refer to K functions. Enum ordinals follow the
Rust declaration order except where indicated. All shared K record definitions
live in `blob.lsrk`. The source order in `oracle/run.py` joins the modules
for each build. The format build includes the entire implementation.

| Rust item | K counterpart and ownership |
|---|---|
| lib.rs modules blob and catalogue, all reexports | The functions and encodings below share the provider and session. No extra state. |
| BlobBuilder, Default, new | `intl_init` creates a ten-byte empty EXICU02 snapshot. |
| register_marker, insert_entry | `intl_insert` with insert false or true. K orders entries, preserves the first singleton flag and first supplied checksum, interns payloads and replaces equal keys. |
| finish | Publish the last complete snapshot. Every successful edit already produced the wire bytes. |
| PostcardBlobProvider, from_bytes | `intl_decode` validates the wire format and computes the index size, then fills the index on a second call. Keep it paired with the same immutable bytes. |
| marker_count, unique_payload_count | K writes the distinct marker and physical payload counts to index words 1 and 0. |
| marker_byte_breakdown | `intl_breakdown` and `intl_hash_text` compute rows, byte totals, order and hex labels. Ties have unspecified order in Rust. |
| DynamicDataProvider<BufferMarker>::load_data | `intl_load` resolves requests and fallback into a 64-byte locale buffer and four u64 words for offset, length, flags and checksum. The caller copies the selected payload. |
| MAX_FORMATTER_CACHE_ENTRIES | `INTL_CAP` is 64 per category. |
| NumberStyle (Decimal, Percent, Currency with code and display) | Style occupies bits 0 and 1. Currency code is borrowed UTF-8. K validates and uppercases it. |
| NumberNotation (Standard, CompactShort, CompactLong), Default | Bits 2 and 3. Zero selects Standard. |
| CurrencyDisplay (Symbol, NarrowSymbol, Code) | Bits 4 and 5. |
| NumberOptions, Default, style, notation, use_grouping, min_fraction_digits, max_fraction_digits | `intl_default(false)`, `intl_equal`, `intl_fractions`. Grouping is bit 6. Precision starts at bits 8 and 24 with 256 for absent. K excludes precision from cache identity. |
| StyleLength (Full, Long, Medium, Short) | Values 1 through 4. Zero denotes absence. |
| DateTimeOptions, Default, date_style, time_style, time_zone | `intl_default(true)` selects Medium date alone. `intl_datetime` takes both style codes, zone presence and borrowed zone name. |
| PluralKind (Cardinal, Ordinal) | Kind 0 or 1. |
| ListKind (Conjunction, Disjunction, Unit), ListWidth (Long, Short, Narrow) | Kind plus four times width. |
| RelativeUnit (Second, Minute, Hour, Day, Week, Month, Quarter, Year), RelativeWidth (Long, Short, Narrow), RelativeNumeric (Always, Auto) | Three times unit plus width plus 24 times numeric mode. |
| IntlCatalogue, from_postcard, provider | `intl_decode` then `intl_open`. K validates IANA and case data and initializes the session. The provider accessor borrows the same byte and index pair. |
| formatter_builds, cache_len | K maintains state word 0 for successful builds and words 1 through 5 for numbers, dates, plurals, lists and relatives. |
| validate_locale | `intl_parse` and `intl_locale` parse subtags and write the canonical key. |
| validate_number_options, validate_plural_options, validate_list_options | `intl_ensure` warms categories 0, 2 and 3. K looks up or builds a plan and returns its live row. |
| validate_datetime_options, format_datetime | `intl_datetime` uses category 1. It checks the time zone before warming the cache. Rendering resolves transitions, calendars, patterns, fields and localized names in K. |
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
are u32. Operations return status or signed length. Destination capacity and
the fixed temporary buffers for date parts and complex number formatting
limit output. K decodes the pinned ICU formats directly. Some malformed
payloads can pass initial checks and fail later. Some errors lose ICU's marker
or context. Sparse locale, calendar and zone cases remain unverified.

The adapter keeps Rust declarations, ABI conversion, storage, error text
and typed provider responses. The packer supplies immutable assets for the
oracle. At build time `oracle/tzdata.py` projects static transition data from
the pinned chrono-tz source. No host formatter or cache runs in the K path.
The three [base snapshot 002](vendor/base/) files are copied unchanged.

## Line accounting

The port contains 3,170 local K lines and 804 vendored K lines. Scaffolding
is separate. Rust oracle programs including the benchmark total 1,784 lines.
The Rust adapter and ABI bridge total 630 lines plus 37 Python preparation
lines. The runner and zone projection use 263 Python lines, the Wasm driver
11 JavaScript lines and the entry script 12 shell lines. Total scaffolding
is 2,737 lines, excluding manifests, locks, generated bindings, vectors and
mutation data.
