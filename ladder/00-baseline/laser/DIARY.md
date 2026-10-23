# Diary — Laser arm, rung 0

Append entries as you work, each starting with a UTC timestamp from `date -u +%H:%M:%S`
and one of these kinds:

- **friction**: what you tried, what happened, what you expected, what you did instead,
  and roughly how long it cost. Every diagnostic you hit is a friction entry; quote it.
- **lookup**: something you had to find out, where you looked, whether you found it.
- **surprise**: behavior that differed from what the code appeared to say, for good or ill.
- **pleasure**: something that was easier than you expected.
- **checkpoint**: `green` (all tests pass and the benchmark prints) or `done` (after the
  idiomatic/fast pass), with the exact commands that proved it.

Specificity is the only thing that matters here. The people who build this language
read every entry. Do not propose language changes; describe what happened.

---

09:58:01 **lookup**: Read SPEC.md, README.md, examples/data_module, examples/field_evolution, examples/worker, and the collection/string/numeric signatures in std/prelude.lsr. Found package-wide names (no imports in examples), derived enums, checked casts, inout calls without call-site markers, UTF-8 validation, and slice conversion. ./bin/laser --help lists native C builds and package tests. No AGENTS.md found in this directory.

09:59:17 **friction**: First ./bin/laser check key_encoder rejected the two test-loop casts at tests.lsr:55 and :56 with E_TYPE_MISMATCH: "as may fail converting i53 to u8; use u8.try_from(x)". Expected the range 2..256 to establish the bound. Replaced both casts with u8.try_from(b).unwrap(); roughly one minute to diagnose and adjust. Masked integer codec casts were accepted.

09:59:30 **friction**: ./bin/laser test key_encoder --human passed malformed/UTF-8 tests but five integer-using tests trapped at codec offset 401..410 (n >> 56), E_TYPE_MISMATCH: "expected matching numeric operands". The checker accepted the mixed shift operands; Pilot did not. Giving shift counts and bitwise constants explicit i64 types, and the restored first-byte XOR an explicit u8 constant. Roughly two minutes including the first test run.

10:00:01 **pleasure**: Explicit bitwise operand types made all eight Pilot tests pass, including signed extrema, 2,049 mixed integer tuples, cross-type ordering, UTF-8 failures, and prefix checks.

10:00:01 **friction**: ./bin/laser build key_encoder --target native --emitter c rejected four intrinsics with E_UNSUPPORTED: "the native target does not yet lower the library function bytes.view", "the native target does not yet lower the library function view.to_list", "the native target does not yet lower the library function int.try_from", and "the native target does not yet lower the library function list.slice". Expected the build to compile the benchmark without test-only helpers, but those helpers were checked too. Replacing string-byte views with a byte list, slice-to-list assertions with element comparisons, bounded casts with masked casts, and test prefix slices with a short construction loop. Roughly two minutes.

10:01:00 **lookup**: ./bin/laser build defaults to an external temporary output directory. The --out option shown by ./bin/laser --help places both generated C and the executable under key_encoder/native instead; did not read or run the default output. Keeping subsequent builds and runs inside this directory.

10:01:00 **checkpoint**: green. ./bin/laser fmt key_encoder; ./bin/laser test key_encoder (8 passed, 0 failed, 0 errors); ./bin/laser build key_encoder --target native --emitter c --out key_encoder/native; ./key_encoder/native/main-c (exit 0, exactly one line: 329973). The benchmark checks all 24,000 decoded values against the originals before printing. Independent total: 72,000 integer bytes + 24,000 string tag/terminator bytes + 196,000 string characters + 24,640 NUL escape bytes + 13,333 Bool/Null bytes = 329,973.

10:01:00 **lookup**: Starting the single bounded idiomatic/fast pass: review codec/bench/tests once, remove the per-string byte-list copy from encoding using bytes.get, and build benchmark strings once from byte lists instead of repeated concatenation. Retain the signed decode accumulation and existing public API, then format, test, build, and rerun once (fix any diagnostics from these changes within this pass).

10:01:20 **friction**: Bounded-pass native build rejected E_UNSUPPORTED: "the native target does not yet lower the library function bytes.len" at codec.lsr:35. Expected the byte length primitive to lower alongside bytes.to_list. Use the original string's byte_len for the loop bound instead; about one minute.

10:01:31 **friction**: The next bounded-pass build rejected E_UNSUPPORTED: "the native target does not yet lower the library function string.byte_len" at codec.lsr:35. Reverted the encoder's direct-byte experiment to the proven bytes.to_list iteration rather than expanding this pass into more native-intrinsic probing. Kept the benchmark's single-conversion byte-buffer construction, which removes repeated string concatenation. About one minute.

10:01:31 **surprise**: ./bin/laser fmt assigns stable item IDs and normalizes the code, but also removed the sign-extension explanatory comment from decode. The arithmetic still restores a signed first byte and accumulates only in-range i64 prefixes; this explanation is retained here.

10:01:44 **friction**: My sed rollback accidentally removed the string loop header. ./bin/laser fmt and build reported E_UNEXPECTED_TOKEN: "expected `=>`, found Newline"; build also emitted six E_UNRESOLVED_NAME: "unresolved name encode" diagnostics and E_CANNOT_INFER: "cannot infer an unconstrained type; add a type annotation" as consequences. Inspected codec lines 25..48 and restored the missing for-loop header with a focused patch. About 20 seconds; this was an editing mistake.

10:02:09 **checkpoint**: done. Completed the one bounded idiomatic/fast pass: benchmark strings now use a byte buffer and one validated UTF-8 conversion instead of repeated concatenation. The encoder retains supported byte-list iteration after two unsupported native length intrinsics blocked the allocation-removal experiment. Final proof: ./bin/laser fmt key_encoder (all unchanged); ./bin/laser test key_encoder (8 passed, 0 failed, 0 errors); ./bin/laser build key_encoder --target native --emitter c --out key_encoder/native (exit 0); ./key_encoder/native/main-c (exit 0, exactly 329973 followed by newline). Removed the temporary test log. Stopping here.
