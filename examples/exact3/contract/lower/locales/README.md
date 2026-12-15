# Contract lowering • locales

The table defines this group's interface in the [shared build](../PLAN.md).
See [coverage.csv](coverage.csv) for implemented scope. All functions are
synchronous. The job lends checked syntax and disjoint output storage. K
owns the decisions, scratch, emitted order and choice of diagnostic span.
The caller retains the original span including its expression occurrence.
No loan survives a call. A trap discards the unpublished result.

| Rust | K | State and publication |
|---|---|---|
| formats::FIELDS | CL_FORMATS_FIELDS | Immutable field order |
| formats::record, records | cl_formats_record, cl_formats_records | K owns CLDR data, lookup, parent patches, byte assembly and default suppression. Caller takes completed byte ranges. |
| intersect::css_number, margin | cl_intersect_css_number, cl_intersect_margin | K checks grammar, finiteness and units and writes lowercase bytes. Original expression span on success and attribute span on refusal. |
| live_time::INSTANT_REFUSAL, check | CL_LIVE_TIME_INSTANT_REFUSAL, cl_live_time_check | K selects the first error from ordered attributes and the interval checks. |
| frames::web_page, check | cl_frames_web_page, cl_frames_check | K owns frame policy and source precedence. |
| frames::is_frame_command, check_command | cl_frames_is_frame_command, cl_frames_check_command | K resolves targets against the view, including indeterminate IDs, and checks capture destinations. |
| media::Literal, literal, check | ClLiteral, cl_media_literal, cl_media_check | Frozen tags 0–5, Words payload selects preload or crossorigin. K owns choices, tokenization and ranges. |
| media::AUDIO, audio_rows | CL_MEDIA_AUDIO, cl_media_audio_rows | Immutable tag. K stages an ordered projection of copied and implied rows for the element visitor. |
| media::SESSION_ACTIONS, check_session | CL_MEDIA_SESSION_ACTIONS, cl_media_check_session | K owns metadata precedence, actions and offset checks. |
| Lowerer::media_metadata | cl_media_metadata | K selects field expressions and prop targets. Expression compiler and plan builder consume requests in order. |
| Lowerer::text_call | cl_strings_text_call | K sequences locale setup, key use, placeholder compilation, conversion, list, call and site publication. |
| Lowerer::push_format_locale | cl_strings_push_format_locale | Job owns three-state format slot. K chooses initialization or reuse and what to load. |
| Lowerer::bake_texts | cl_declare_strings | K chooses tables, slot, direction, retained keys, formats and publication. Job owns Plan and tables. |

Run ./check.sh with the environment in PORTING.md. Run ./check.sh bench
for alternating pairs of optimized Rust and K on CSS number recognition.
Each sample uses the same fixed input batch and checks its accepted count.
Report raw elapsed nanoseconds and peak process RSS. No parity claim.

## Joining and ownership

The lead supplies the common base 006 modules, number, the frozen lowering
types and foundation once. Append the files in [sources.txt](sources.txt)
in order. `python3 -B oracle/join.py` prints the standalone join with this
prefix. No Rust files or generators are needed for that build. The group's
private ClLocalesRow stays within the joined library.

A projected attribute consists of little-endian u32 name and payload
lengths, one kind byte, the UTF-8 name and the payload. Kind 0 is an
uninterpreted expression, 1 a UTF-8 string, 2 a little-endian binary64
literal, 3 false and 4 true. A frame view is in source postorder, with
each node followed by its u32 attribute count and those rows. Nodes use
kind 4 for an element, 3 for unexpanded syntax and 0 otherwise. Original
expressions, source IDs, end positions and spans stay in the producer's
generation. A diagnostic result packs the span selector above the byte
count of the ID, NUL and message. Zero succeeds. Selector 0 means the
element, positive ordinals start at 1 and bit 31 selects the expression.
A positional frame source has expression ordinal 0. The top two u64
values mean bad input and short output respectively. Scratch is private
until success or a complete diagnostic. Retry with fresh loans.

The job owns the sorted maps, slot IDs, expression compiler, site
collection, assembler and Plan builder. These producers are Rust in the
isolated integration run. K returns the ordered requests they execute.
An error from a producer terminates the sequence immediately. The text
cursor carries the last operation below its argument ordinal or list
size. Table batches use exclusive byte ends. The declaration pass writes
pairs of table index and direction, then returns flags to allocate the
locale slot (1), publish it (2) and publish the format slot (4).
The checked tables contain their base locale. K merges the used key and
translation streams without allocating a second map.

## Checking

Run `./check.sh` in the environment in [PORTING.md](../../../PORTING.md).
Use the pinned Rust toolchain, Node, Python 3 and Cargo's locked offline
registry. A fresh scratch directory holds generated bindings, the isolated
Rust tree, traces and command logs. The adapter serializes supported
calls and translates their results to existing Rust types. It substitutes
only constants at build time. The check regenerates the vectors into
scratch, compares them with the committed file, replays the same fixture
through the adapter and exercises all six replaced modules. It then
checks the native library, three-arm replay, Wasm, seeded faults and
unmodified crate and dependent tests, including their ignored cases.
The complete command records all three rungs in the scratch evidence.json
printed at exit. The lead stages a copy without evidence and receives
a new file in that copy. Existing tracked evidence is left intact.

`./check.sh harvest` writes fresh vectors.tsv in the scratch directory.
`./check.sh replay` replays the committed file directly.
`env -u RUST_TREE ./check.sh k-only` builds native and Wasm and replays
the committed cases without reading the Rust tree. `./check.sh differential` stops
after rung 2. Run `oracle/mutate.sh intersect live_time projection frames
media direction strings formats` for the additional development sweep.
It runs kmutate on one implementation file at a time with the reachable
subset of the Wasm tests. The three constant-only data files contain no
executable branches.

## Scaffolding

The adapter has 658 source lines under oracle/adapter, including the
installer and isolated suite runner. The remaining oracle drivers,
generators, mutation tools and K tests have 2,777 lines, plus the
ten-line check.sh. These counts exclude vectors.tsv, benchmark samples
and generated bindings. None of the scaffolding counts toward the 909
assigned Rust lines.

## Native audit inputs

Set RUST_TREE, LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR
in the environment. The pin variables are EXACT3_PIN and K_PIN or
LASER_PIN. Cargo's JSON artifact messages locate the actual libraries
selected for that build. Release LTO is disabled so rustc can link the
reference driver to those libraries on either host. Each check prints
the snapshot matching each K file in the lead's shared vendor/base and
rejects stale or unpublished bytes. The check regenerates the Debug escape property
from the active Rust toolchain across the complete Unicode scalar space
and compares it with unicode.lsrk. The runtime adapter has no serde
derives. The oracle compares refusals with their spans, IDs and messages.
No exported function returns a float. Numeric input rows preserve raw
binary64 bits, including signed zeros. Debug observations of NaN use the
NaN class. No platform math operations are used.

Both native drivers compile generated.rs. They use the same fixed seed,
grammar and expression producer. The reference writes length-prefixed
answers into a pipe. The K-backed driver checks each answer before
advancing, including the complete formatting bytes, diagnostic text,
assembly results, selected key/value rows and metadata requests. Every
entry has a million cases. The byte projection check includes all 256
kind bytes, truncated lengths, controls and invalid UTF-8, which cannot
be passed to the typed Rust string API. The per-call omission test
returns a default from each K boundary in turn and requires a different
result or a failed fixture, with a marker proving that fault ran.

The Unicode and transform key vectors exercise the byte before uppercase
A, uppercase A itself, the next letter and the last digit allowed by
the alphanumeric scanner. The full check also changes each comparison
at A and requires a replay failure. Production comparisons of variable
strings use the foundation byte loop. Expected output bytes in replay
are compared by an independent loop.

The generated bindings check slice lengths before passing u32 counts.
The record pool is fixed and its maximum output size is checked against
the batch stride for every listed locale. The adapter checks the byte
product before allocation. The diagnostic low word and command low word
are fields of packed values. No count is narrowed from an unchecked
host length. On invalid checked-table input such as a missing base
the K declaration pass returns CL_NONE and the Rust shim panics.


## Input limits and scaling

One projected byte slice fits in u32. Format batches reserve 4,096
bytes per table, so one call can hold up to 1,048,575 tables. A larger
batch fails checked conversion in the Rust shim. Rust can represent
larger lengths on 64-bit machines. Duplicate variant detection scans
previous variants, taking quadratic time on many distinct variants.
The independent audit observed matching answers through 4,000 variants.
