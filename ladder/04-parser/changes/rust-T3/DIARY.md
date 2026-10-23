# Diary — rust arm, parser change task T3

Append entries as you work, each starting with a UTC timestamp from `date -u +%H:%M:%S`
and one of these kinds:

- **friction** `[prior-clash|lookup|language|tooling]`: what you tried, what happened, what you expected, what you did instead,
  and roughly how long it cost. Every diagnostic you hit is a friction entry; quote it.
- **lookup**: something you had to find out, where you looked, whether you found it.
- **surprise**: behavior that differed from what the code appeared to say, for good or ill.
- **pleasure**: something that was easier than you expected.
- **checkpoint**: `green` (all tests pass and the benchmark prints) or `done` (after the
  idiomatic/fast pass), with the exact commands that proved it.

Specificity is the only thing that matters here. The people who build this language
read every entry. Do not propose language changes; describe what happened.

---

19:37:37 **lookup**: read REQUEST.md, `src/parser.rs` (`Ref`, `resolve`, `resolve_expr`, `dump`), `tests/goldens.rs`. Binders are tracked in `resolve_expr` as a `Vec<(&str, Span)>` scope stack, with params, match vars and arrow params all pushed as bare spans, so nothing records which kind of binder it was. Found it at the first try by grepping `resolve`.

19:38:01 **friction** `[tooling]`: ran plain `cargo test` for a baseline before changing anything. It failed to build: `error: couldn't read \`examples/../../fixtures/public/p05_strings_templates.exact\`: No such file or directory (os error 2)` (also p07, p10), `error: could not compile \`exact_lexer\` (example "benchmark") due to 3 previous errors`. `examples/benchmark.rs` does `include_str!` on fixtures outside this directory, which aren't shipped here, and `cargo test` builds examples. I expected the baseline to be green. I ran `cargo test --tests` instead, which skips the example: 40 + 23 pass. I didn't create the fixtures because I can't know what's in them, so the benchmark can't print. Cost ~1 min.

19:38:05 **surprise**: correction to an entry I wrote too early. I first put down here that no existing golden had a binder-resolving entry, but the grep I ran with it (`grep -c 'to\\":{' tests/goldens.rs`) actually prints `22`. So 22 golden lines change their expected text, and `tests/goldens.rs` opens with `// Generated from fixtures/public/*.json by the maintainers. Do not edit.`, while the generator and fixtures aren't in this directory. REQUEST.md says to update them, so I'll edit the file by hand.

19:38:36 **friction** `[language]`: I gave the new `Binder { span: Span, kind: BinderKind }` struct `#[derive(Debug, Clone, Copy, PartialEq, Eq)]`. `cargo build` said `error[E0277]: the trait bound \`Span: Eq\` is not satisfied --> src/parser.rs:150:5 ... in this derive macro expansion`. `Span` only derives `Debug, Clone, Copy, PartialEq`, and since `Binder` holds a `Span`, its derived `Eq` can't exist. I expected a span of three `u32`s to already be `Eq`. I dropped `Eq` from `Binder` and left `Span` alone (kept `Eq` on the field-less `BinderKind`). Cost <1 min.

19:38:54 **pleasure**: the change is small because the resolver is already one scope stack, so params, match vars and arrow params each need only one push site to say what they are. I swapped `Span` for `Binder` in the stack element and `Ref::to`, and the `rev().find()` lookup carried over unchanged. All three acceptance goldens passed the first time the build went through.

19:39:32 **lookup**: to update the 22 goldens without hand-editing escaped JSON, I took the `left:` text from each failing test's `assert_eq!` panic in `cargo test --tests` output. I checked that deleting `,\"kind\":\"(param|arrow|match)\"` from it gives exactly the `right:` text (22/22 matched, so the only change is the requested addition). Then I spliced the kinds in order into each `to\":{…}` object of that test's line in `tests/goldens.rs`. The acceptance examples are in a new file `tests/binder_kinds.rs` with raw strings, so the "Do not edit" generated file only got the expected-text change.

19:39:32 **checkpoint** `green`: `cd exact_lexer && cargo test --tests` → binder_kinds 3 passed, goldens 40 passed, lexer_goldens 23 passed, 0 failed. `cargo clippy --tests` prints no warnings. `cargo run -q -- /tmp/t3_in.exact` (Input 3) prints the golden's resolve array with `"kind":"param"/"match"/"param"`. The benchmark does **not** print: `cargo run -q --example benchmark` → `error: couldn't read \`examples/../../fixtures/public/p05_strings_templates.exact\`: No such file or directory (os error 2)`, the same missing-fixtures problem as 19:38:01. So this is green for the tests only, not for the benchmark half of the definition.

19:39:55 **friction** `[tooling]`: `cargo fmt --check` for the idiomatic pass reported diffs in two files. One was my new `tests/binder_kinds.rs` (long raw-string args to `dump(` get wrapped). The other was every line of the existing `tests/goldens.rs`, which is generated with 2-space indentation and was never rustfmt-clean. I expected only my file to show up. I ran `rustfmt --edition 2021` on `tests/binder_kinds.rs` and checked `src/parser.rs` alone, and left `goldens.rs` in its generated layout. Cost <1 min.

19:40:15 **checkpoint** `done`: idiomatic pass. I added `BinderKind::at(self, span) -> Binder`, so the three scope push sites read `BinderKind::Param.at(p.span)`, `BinderKind::Match.at(e.span)` and `BinderKind::Arrow.at(e.span)` instead of three multi-line struct literals; `dump` writes the kind via `quoted(&mut out, binder.kind.as_str())`. Proved by: `cd exact_lexer && rustfmt --edition 2021 --check src/parser.rs` (clean); `cargo clippy --tests` (no warnings); `cargo test --tests` → binder_kinds 3/3, goldens 40/40, lexer_goldens 23/23; `cargo run -q -- /tmp/t3_in.exact` prints Input 3's resolve with `"kind":"match"`. The benchmark still doesn't build (`cargo run -q --example benchmark` → `couldn't read \`examples/../../fixtures/public/p05_strings_templates.exact\``), because its fixtures aren't in this directory. Plain `cargo test` fails for the same reason, so it has to be run as `cargo test --tests`.
