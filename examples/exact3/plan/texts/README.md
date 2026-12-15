# exact-plan texts

This group owns three files under [PLAN.md](../PLAN.md). The table defines
the interface first. See coverage.csv for what has actually landed.

| Rust | K | Owner |
|---|---|---|
| strings::MAX_STRING | PLAN_MAX_STRING | Lead's immutable constant |
| validate_message, placeholders | plan_validate_message, plan_placeholders | Scanner advances over caller UTF-8. The caller keeps name spans alive. First syntax error ends iteration. |
| fill | plan_fill | Job resolves each occurrence in order and holds spans until its byte limit passes. Caller supplies values. |
| hour_cycle, format_tag | plan_hour_cycle, plan_format_tag | Read-only tags, canonical cycle code or zero. Result writer owns tag bytes. |
| Plan::resolve_locale, localized, format_data | plan_resolve_locale, plan_localized, plan_format_data | Plan lends table and string views. Lookup returns source positions, never pointers. |
| Plan::validate_texts | plan_validate_texts | Read-only projection, first bad reference returned to validator |
| i18n::PluralCategory::{Zero,One,Two,Few,Many,Other}, as_str, parse, plural_category | PlanPluralCategory in declaration order, plan_plural_category_as_str, plan_plural_category_parse, plan_plural_category | Immutable words, unsigned magnitude including i64 minimum |
| MatchKey::{Exact,Plural,Wildcard}, CompiledVariant::{key,pattern} | PlanMatchKey, PlanCompiledVariant | Message job owns variant arena and lends source spans |
| CompiledMessage::{Simple,Match}, compile_message | PlanCompiledMessage, plan_compile_message | Private candidate, then ordered variants and selector or first error |
| CompiledMessage::referenced_placeholders, evaluate | plan_compiled_message_referenced_placeholders, plan_compiled_message_evaluate | Job owns sorted distinct names, selection and fill. Caller owns callback and limit. |
| CatalogIssue::{MissingKey,UnusedKey,InvalidMessage,PlaceholderMismatch,UntranslatedAxLabel}, audit_locale_catalogs | PlanCatalogIssue, plan_audit_locale_catalogs | Audit owns base names, temporary messages and ordered issues, including error bytes and both name sets |
| pseudo_localize | plan_pseudo_localize | Job owns UTF-8 output including padding |
| surface_arguments::MARKER, record_len, record | PLAN_SURFACE_MARKER, plan_record_len, plan_record | K measures then emits the record. Rust const evaluation needs separate evidence. |
| declared | plan_declared | Product job scans arbitrary bytes, validates names and owns ordered declaration index |
| Undeclared::{Name,Arity}, surface, undeclared | PlanUndeclared, plan_undeclared_surface, plan_undeclared | Job borrows plan and declarations, owns distinct findings in encounter order |

No persistent loans. The session retains input through all uses of a span.
A synchronous job drops its private arenas on refusal or cancellation.
A trap discards the job. No operation has a resumable work budget.
Rust tests remain the oracle. No shipping implementation changes.

Run `./check.sh` here after sourcing lane-env.sh. `./check.sh bench`
will compare **Unicode hour cycle lookup** on mixed tags, alternating
optimized Rust and K, checking answers with a repeated Rust noise control.
Report paired medians and quartiles, memory and misses. Require a measured
win or equivalent instructions plus integrated evidence before adoption.

## Build and replay

Outside the lane supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE (the pinned Rust workspace). Use a build
directory outside RUST_TREE. The harness uses offline locked Cargo,
rustup, Python 3, Node, and llvm-ar on macOS. Scratch is a new directory
beside CARGO_TARGET_DIR. The Rust oracle emits fresh vectors each run.
[The capture](oracle/vectors.bin) is the reference stream identified by
the digest in evidence.json. Each case is an operation byte followed by
two u32 little-endian length-prefixed byte strings, input and answer.
[The generator](oracle/harvest.rs) includes the inputs from both strings
tests. The i18n and surface modules cover four and five tests respectively.
Generated K fixtures stay in scratch.

Join the lead files in PLAN.md order through pool, then the unmodified
base 002 text and number files once, then hour, common, strings, locales,
plural, message, audit, surface and api. No Rust source is required for
the K build. Append oracle/replay.lsrk and generated tests only for replay.
The K implementation is 1,183 lines excluding the lead and vendored code.
The harness outside oracle/adapter is 1,148 source lines including 140
lines of wire encoding shared with the adapter. The adapter directory
has 383 lines. These totals exclude generated bindings and captured data.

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
| 4, 16 | Fill or evaluate. Tag 0 refuses, 1 carries output, 2 requests a name. Append one presence byte and optional value per callback, then resume with all replies. |
| 5–9 | Formatted tag, validation field/row, resolved row, localized entry, format row and optional cycle |
| 10–13 | Category ordinal, parsed ordinal or 255, category word, pseudo-localized bytes |
| 14, 15, 17 | Diagnostic or compiled message, sorted names, ordered issue fields |
| 18–21 | u64 record size, raw record, declarations or diagnostic, ordered unique violations |

The Rust adapter materializes API types and lends names back from the
original plan. It owns callback invocation and retains earlier replies.
The K job decides which callback to request and when to stop. The
adapter rebuilds Rust vectors, maps and strings from K outputs. No
persistent K arena crosses FFI. Category names are exported as static
storage by the build and selected by K at runtime. The adapter's
`PluralCategory::as_str` is runtime-only. The generic const record
constructors, marker, copy helper and borrowed surface getter remain in
Rust in the integrated suite. This caps the surface row at partial even
though K builds and replays the runtime equivalents.
