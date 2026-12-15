# JS Intl port study

The lane pins are in evidence.json. The reference has four inline tests.
The first 27 fraction cases include all four inputs from the defaults
test. Three source edits changing decimal, percent and compact defaults
failed the Rust vectors. This pure projection has no allocation or
verification sites. It says nothing about precision of decimal conversion.
The example target in scratch appends a harness to the exact private
module source and links the unchanged library for public entry points.

## Decimal preparation

Base snapshot 002 number.lsrk supplies the internal shortest digit routine.
Joining it unchanged lets K request even ties without writing and parsing
a scientific notation string. The scale is applied to the decimal point
before rounding, with 660 stack digit slots and a separate 20-byte
significand. The API covers the scales used here (0 and 2). The oracle
includes all ten percent examples, raw extremes, NaN and infinity refusal,
padding to 255, carry and negative zero. The three inline catalogue tests
are represented. Scalar option equality is for well-formed encoded options.

[Raw paired samples](oracle/bench.txt) use 20,000 conversions to owned
UTF-8 strings per sample, optimized builds on this Linux host and a Rust
control after each pair. The first pair warms both arms. Median K time was
5.56 ms against Rust 3.27 ms. All nine pairs were slower in K. The 2,504
KiB high-water RSS includes both arms, allocator and harness. The binding
copies into a String and checks UTF-8. This cannot isolate kernel cost.
Keep shipping Rust.

## Wire format and integration

Base snapshot 002 text.lsrk supplies comparison and UTF-8 validation.
The remaining Postcard subset, sorted insertion, payload interning,
marker index, counts, exact and prefix search, and breakdown are local K.
Each builder edit reads an immutable previous encoding and writes a new
one. This simplifies rollback but copies the whole prefix on each edit.
Expect quadratic packing time. Payload offsets refer into one immutable
source. Callers must keep index and source paired. Duplicate hashes use
the last marker. Ties in Rust byte totals inherit randomized HashMap
order, so ordered comparisons use unequal totals. The index uses u32
offsets and supports at most u32-addressable borrowed input and storage.

The first provider replay failed insert_7 on all three arms. A variable
needle passed to eq_at compiled to length zero. Switching to base_compare
fixed this and a new bad-magic case covers an eight-byte impostor. The
compiler reproducer is in the lane BLOCKERS.md. A loop using a record
field bound required a temporary. The current record import trial does
not carry record arguments through helper calls, so private cursor and
wire records stay together in blob.lsrk.

Integration stages the two original crates in scratch. The stock source
is unchanged. The second build keeps both lib.rs files and the catalogue
test block byte-for-byte, reusing Rust data declarations for the ABI.
The generated bindings have their own crate so the original ban on
unsafe code still applies. The adapter owns Vec storage and conversion
to Rust return types. The collator test only asks for bad magic. The
catalogue tests do not construct any successful locale formatter.

## Embedded fallback

The K reader uses the two singleton marker hashes from the pinned ICU
marker IDs. It reads the three fixed-width likely-subtag maps and
VarZeroVec16 parents from the blob. It normalizes and steps language,
region and script priority with saved variants, subdivision and region.
Nine additional queries compare response bytes and resolved metadata
against a Rust provider constructed with small synthetic maps. This also
caught a mutation targeting the wrong occurrence of the root key. The
runner now requires unique mutation sites. Each repeated output check
uses a scoped view to release the shared loan before the next query.
Malformed cyclic parents terminate with a bounded search.

## Formatting from real data

oracle/pack builds the unchanged packer offline in its own small
workspace. A pruned 118,981-byte blob supplies the same payloads for
both arms. The Rust oracle uses the public IntlCatalogue API, then
projects the corresponding inputs from the provider to keep Pilot
vectors small. K parses ICU decimal symbols and digits, sign patterns,
plural relations and list patterns, including anchored sparse DFA
conditions for Spanish. The 31 groups exercise Indian grouping, Arabic
digits, percent sign order, cardinal and ordinal selection including
non-finites, and list inputs from zero to four items. Twelve mutations
failed. These checks isolate rendering from provider selection and
cache ownership. The K readers implement the pinned binary formats
locally. No external Rust formatter is linked into the adapter.

## State and additional formatters

K maintains FIFO ranges into the immutable blob and a compacting key
pool. No host map or callbacks. A hit does not promote the key. The test
generator emits Rust build count and occupancy after each request,
including failed validation, private extensions, overflow and reuse.
The public consumer in probe.rs exposed 33 mismatches on 2,417 lines.
Four-digit compact significands needed a grouping minimum of two.
The pinned locale parser rejects en_US. Two French failures remained.
Adding 1000 and 1200 exposed an incorrect pattern change when consecutive
powers share a divisor (66/68). A carry now compares the next power.
The replay passed 68/68 and the consumer traces matched byte for byte.

## Dates and provider checks

The chrono-tz build dependency supplies only pinned static zone rows.
oracle/tzdata.py checks the row count for each of 597 names and
transcribes those constants into binary columns. K finds the transition
by UTC time, floors milliseconds, converts days on a March-based 400-year
cycle, interprets ICU packed Gregorian skeletons, names and glue, and
resolves BCP47 zone IDs and metazones through two ZeroTries. A missed
trie discriminator initially forced 56 localized names to GMT offsets.
Correcting the reader closed all 56 differences. Standalone short time
includes seconds in this reference. Combined short time omits them.
The date vector group replays a projected real blob, spring and fall
transitions, 2100, negative milliseconds, unknown zone, out-of-range
epoch, and per-call cache counters. The broader native trace now matches
on 3,358 lines. Other calendars, extension overrides and historical
timezone edge cases remain outside this evidence.

Blob hashes use the unmodified base 002 codec. Three invalid embedded
fallback tables now join the standalone corruption suite. Typed ULE
values are checked before loading the optional fallbacker. Unvalidated
lookup keys remain raw per ICU. Rust randomizes equal-byte breakdown
ties, so vectors use distinct sizes. K retains input order for ties.

## Case mapping and Gregorian checkpoint

Case conversion now reads the supplied CaseMapV1 CodePointTrie directly.
K validates the fast index and exception row bounds, reads deltas, simple
slots and full mappings, and applies contextual Greek, Armenian, Turkic
and Lithuanian rules. The Greek precomposed property bytes are transcribed
from icu_casemap 2.4.0, under vendor/ICU4X-LICENSE. The consumer compares
upper and lower outputs for every Unicode scalar in English in ascending
1024-code-point batches. This does not exercise every ordering of combining
marks. Twelve focused casing examples share one real provider vector.
The checkpoint had 109 passing groups, 73 refused mutations and 4,496
matching native consumer lines. The native probe includes the pruned
asset's refusal of unavailable calendars. A second asset is needed for
successful use of those calendars.

## Calendar expansion

With all calendar markers packed, the K Gregorian-only planner refused
valid dates. The new planner resolves explicit calendars and region
preferences before publication. calendars.lsrk handles solar and lunar
conversions, Julian-based epochs, Hebrew postponements, tabular Hijri,
Umm al-Qura, Japanese era codes, and East Asian month lengths and mean
solar terms outside the official tables. The first 1,320 English and
French comparisons found 64 differences in narrow eras, leap labels
and Hebrew month numbering. Extending to ten locales exposed numeric
override fields including Japanese first years, Han days and Hebrew
numerals. All 6,600 date lines then agreed. These sample eleven instants
per calendar and style, without exhaustively checking dates or locales.

calendar_data.lsrk transcribes month masks, leap ordinals and civil
new-year coordinates from icu_calendar 2.4.0 china_data, korea_data,
qing_data and ummalqura_data. Year selection and arithmetic run in K.
Marker IDs are the big-endian hashes from the corresponding ICU marker
types. The Persian correction years and calendar mathematics adapt
calendrical_calculations 0.2.4, including algorithms from Calendrical
Calculations by Reingold and Dershowitz. See vendor/CALENDRICAL-LICENSE
and vendor/ICU4X-LICENSE. No external Exact3 implementation is used.
