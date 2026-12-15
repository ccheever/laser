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
