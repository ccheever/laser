# exact-plan texts

This group owns three files under [PLAN.md](../PLAN.md). The table defines
the interface first. See coverage.csv for what has actually landed.

| Rust | K | Owner |
|---|---|---|
| strings::MAX_STRING | PLAN_MAX_STRING | Lead's immutable constant |
| validate_message, placeholders | plan_validate_message, plan_placeholders | Scanner advances over caller UTF-8. The caller keeps name spans alive. First syntax error ends iteration. |
| fill | plan_texts_next, plan_fill | Job resolves each occurrence in order and holds spans until its byte limit passes. Caller supplies values. |
| hour_cycle, format_tag | plan_hour_cycle, plan_format_tag | Read-only tags, canonical cycle code or zero. Result writer owns tag bytes. |
| Plan::resolve_locale, localized, format_data | plan_resolve_locale, plan_localized, plan_format_data | Plan lends table and string views. Lookup returns source positions, never pointers. |
| Plan::validate_texts | plan_validate_texts | Read-only projection, first bad reference returned to validator |
| i18n::PluralCategory::{Zero,One,Two,Few,Many,Other}, as_str, parse, plural_category | PlanPluralCategory in declaration order, plan_plural_category_as_str, plan_plural_category_parse, plan_plural_category | Immutable words, unsigned magnitude including i64 minimum |
| MatchKey::{Exact,Plural,Wildcard}, CompiledVariant::{key,pattern} | PlanMatchKey, PlanCompiledVariant | Message job owns variant arena and lends source spans |
| CompiledMessage::{Simple,Match}, compile_message | PlanCompiledMessage, plan_compile_message | Private candidate, then ordered variants and selector or first error |
| CompiledMessage::referenced_placeholders, evaluate | plan_compiled_message_referenced_placeholders, plan_compiled_message_evaluate | Job owns sorted distinct names, selection and fill. Caller owns callback and limit. |
| CatalogIssue::{MissingKey,UnusedKey,InvalidMessage,PlaceholderMismatch,UntranslatedAxLabel}, audit_locale_catalogs | PlanCatalogIssue, plan_audit_locale_catalogs | Audit owns base names, temporary messages and ordered issues, including error bytes and both name sets |
| pseudo_localize | plan_pseudo_localize | Job owns UTF-8 output including padding |
| surface_arguments::MARKER, record_len, record | PLAN_SURFACE_MARKER, plan_record_len, plan_record | K requests spans in order, computes the size and refuses a wrong array bound. See the const adapter below. |
| declared | plan_declared | Product job scans arbitrary bytes, validates names and owns ordered declaration index |
| Undeclared::{Name,Arity}, surface, undeclared | PlanUndeclared, plan_undeclared_surface, plan_undeclared | Job borrows plan and declarations, owns distinct findings in encounter order |

No persistent loans. The session retains input through all uses of a span.
A synchronous job drops its private arenas on refusal or cancellation.
A trap discards the job. No operation has a resumable work budget.
Rust tests remain the oracle. No shipping implementation changes.

## Build and replay

Supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
and RUST_TREE. Select the Rust toolchain in rust-toolchain.toml with
RUSTUP_TOOLCHAIN. Use scratch directories outside the source trees.
The harness uses offline locked Cargo, Python 3, Node, a C11 compiler,
the system archiver and the compiler's Wasm tools. It prints a fresh
work directory under TMPDIR on the first line. Each run leaves its
evidence.json and logs there. No command updates a tracked snapshot.

The runner takes the compiler commit from K_PIN or LASER_PIN. Without
those variables it uses LASER_PIN_FILE or KPORT/compiler-pin. A compiler built in a Git checkout can use the
checkout's HEAD instead. The report also records a SHA-256 digest of
the executable and runs rustc --version. For an exported Rust tree
without Git metadata supply EXACT3_PIN.

* `./check.sh` verifies the K, regenerates the independent Rust
  capture, checks it against the committed bytes, runs three-arm
  replay, probes allocation failures and runs integration tests.
* `./check.sh k-only` builds and tests from the capture with RUST_TREE
  unset. This mode needs neither Cargo nor the Rust workspace.
* `./check.sh bench` writes bench.csv and cost.csv in scratch. It
  alternates optimized Rust and K with a repeated Rust noise control.
* `./check.sh faults` reruns kmutate with its default seed and
  40 faults per implementation file. The driver copies just the join,
  the test runner and the committed vectors to a temporary plan root.
  It compares the fresh rows to mutation-results.tsv, ignoring only time,
  and requires an explanation for every survivor. Use `--jobs 1` to run
  serially. The ordinary gate checks the committed rows against source
  lines and records their digests. Only the faults mode runs kmutate.
  For a new sample use `python3 -B oracle/faults.py` and inspect the
  printed scratch directory before replacing the tracked tables.

[The capture](oracle/vectors.bin) is the reference stream identified by
the digest in evidence.json. Each case is an operation byte followed by
two u32 little-endian length-prefixed byte strings, input and answer.
[The generator](oracle/harvest.rs) includes the inputs from both strings
tests. The i18n and surface modules cover four and five tests respectively.
Generated K fixtures stay in scratch.

Join types, entry, base 002 text, reader, writer, debug, pool, base 002
number, hour, requests, common, strings, locales, plural, message, audit,
surface and api in that order. The two vendored modules are unchanged.
No Rust source is required for the K build. For native record imports,
run the lead's oracle/records.py on the joined file and build imported.lsrk
beside fields.lsrk. The harness replays the entire stream through both
native libraries. Append oracle/replay.lsrk and generated tests only to
the standalone join. Run the scalar Wasm build on requests.lsrk alone.

The implementation has 1,295 K lines outside the lead and vendored code.
The harness outside oracle/adapter has 2,198 source lines, including 140
lines of wire encoding shared with the adapter. The adapter has 653
lines including the Wasm decoder and interpreter. These counts exclude
the generated bindings, reproducers, check.sh and captured data.

## Checking limits and refusals

The standalone library and imported build both run the full capture.
A separate probe instruments a scratch copy of the emitted C to count
entries into the group's functions. It first checks an exact-fit call.
It then refuses each attempted arena append separately, requires the
K refusal sentinel, checks every destination byte and retries. This
probe leaves the compiler, generated runtime and release binaries alone.
The mutation runner compiles the K tests and this probe on the mutated
join with Lean enabled. A surviving change needs a test or an equivalence
argument in mutation-survivors.tsv.

The Plan join shares base 002, which predates base_whitespace. Both
native builds compare plan_texts_space with char::is_whitespace for
all 1,112,064 Unicode scalars from the selected Rust toolchain. No
operation returns a floating-point result or calls platform math.

## Runtime contract

`plan_texts_call(op, data, edit result)` publishes the complete response
only if it fits and returns its required byte count. PLAN_NONE signals
malformed transport or capacity refusal. Strings are u32-length UTF-8.
Operation 20 accepts arbitrary bytes. See oracle/wire.rs for the exact
projection of the Rust values. A table's entries are in plan order.
Catalog inputs and declaration maps iterate in Rust BTree order.
Output indices address these projections. Text backing stays immutable
through the job. Header and slot checks assume prior structural validation.

| Operation | Response |
|---|---|
| 1 | Hour cycle 0, 12 or 23 |
| 2, 3 | First diagnostic or empty success, ordered name offset/length pairs |
| 4, 16 | Fill or evaluate. Tag 0 refuses, 1 carries output, 2 requests a name. Replay accepts a captured prefix of replies. The adapter sends operation 4 once with all replies after the scan. |
| 5–9 | Formatted tag, validation field/row, resolved row, localized entry, format row and optional cycle |
| 10–13 | Category ordinal, parsed ordinal or 255, category word, pseudo-localized bytes |
| 14, 15, 17 | Diagnostic or compiled message, sorted names, ordered issue fields |
| 18–21 | u64 record size, raw record, declarations or diagnostic, ordered unique violations |
| 22 | Borrowed string slot for Arity (0) or Name (1) |
| 23, 24 | Marker bytes and constant category vocabulary |
| 26 | Ask for a selector (2), refuse a missing arm (0), or return the selected pattern (1). |

The callback path borrows one immutable UTF-8 pattern for the entire
fill. Start plan_texts_next with five u64 words [0, limit, 0, 0, 0]
and reply u64::MAX. Keep the same bytes and state across calls. K
validates once, charges the previous reply and scans to the next
name. On tag 2 the words hold resume offset, remaining budget, raw
fallback length, name offset and name length. Call the user once and
pass the byte length or u64::MAX for absence. Tag 0 stops the job.
Tag 1 leaves the final budget in word 1 for one exact-size render.
Operation 26 handles the selector separately for compiled messages.

Each request examines only the intervening pieces. A full render makes
one more pass. Time and storage grow linearly in the pattern, replies
and output, excluding user callback work. The packed job and result
must each fit the existing u32 transport. The capacity probe counts
exactly 20,000 pieces and zero pushes across 20,000 adjacent requests.
The Rust overlay runs 44 fills of 20,000 names plus one compiled match
and checks callback order and limits.

The Rust adapter materializes API types and lends names back from the
original plan. It owns callback invocation and retains earlier replies.
The K job decides which callback to request and when to stop. The
adapter rebuilds Rust vectors, maps and strings from K outputs. No
persistent K arena crosses FFI. The surface getter lends two
string slots for Name and one for Arity. K returns the selected index.

## Calling K from Rust constants

Rust cannot call native FFI during constant evaluation. Build the three
scalar K exports in requests.lsrk for Wasm as well. The same code now
runs for static arrays and dynamic inputs. The only data exported once
are constants (MAX_STRING, MARKER and the bytes backing category names).

* plan_texts_request chooses the next source span and checks the final
  array size. plan_texts_advance checks the proposed completion and
  computes its endpoint. The Rust caller lends its marker, name, NUL or
  named field, copies the selected bytes when writing and maps refusal
  to the public panic. Measurement runs this protocol without a destination.
* plan_texts_category_span selects the start and end of the canonical
  word. The caller borrows that range from the static vocabulary.
* oracle/adapter/decode.py reads the compiler's Wasm, resolves branches
  and immediates and keeps the data segment. It never evaluates a call.
  oracle/adapter/wasm.rs interprets these instructions with fixed arrays
  for locals and operands. It supports just this scalar instruction subset.
  An incompatible compiler output fails the build. There is no fallback.
* oracle/scalar.js executes the actual Wasm in Node. oracle/native.rs
  compares those results with the const interpreter at runtime and each
  native build. After the two upstream suites, a separate Rust client
  checks static and dynamic calls, borrow identity and both size failures.

The Wasm backend still lacks arenas. Full parsing and allocation run on
native K. This experiment covers the host adapter on the pinned toolchain.
It makes no claim for a whole-crate freestanding or no_std build.
