# Exact Forma in Laser K

Experimental port of `exact-forma` at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The [plan](PLAN.md) assigns all 53 source and 23 test files. The group ledgers listed in the [manifest](GROUPS.tsv) record implemented
operations and their evidence. Each Rust file occurs in one group ledger. The [manifest](GROUPS.tsv)
orders the groups. All unimplemented logic and state remain Rust.
The real reference stays unmodified.

## Ownership contract

An owner named Source, Check, Folding, Cache, Edit, Transaction, File or
Exchange means the corresponding Forma owner in [the design](PLAN.md#publication-charge-and-cleanup).
Caller indicates an immutable input or caller-kept returned descriptor.
The writer owns scratch, validates and publishes a root, then releases
its temporary rows. Projections borrow that root. A consumer retaining
a projection copies its backing rows. A callback becomes an explicit
request and completion. Rust can perform the requested filesystem
operations. The decision to publish, retry or clean up belongs to K.

## Public interface

This mapping is a contract for all groups. A row here makes no coverage
claim. Paths refer to definitions under `rust/forma`. Names use the
public re-export paths, including hidden work measurement. Fields follow
the Rust spelling with a reserved word escaped by `_id`. Variants are
stored in declaration order in [types.lsrk](types.lsrk). Tuple fields
follow argument order. Derives use value copies, structural comparisons
and empty or zero defaults on the indicated owner's tables. A module
denotes a function prefix. See each group’s coverage.csv for implementation status.

| Public Rust item | K counterpart | Owner | Definition |
|---|---|---|---|
| `At { value, line, col }` | `FormaAt` | Source | `src/syntax.rs:33` |
| `Atom { Base, Min, Max, Clamp }` | `FormaAtom` | Check | `src/residual.rs:31` |
| `Axis { name, values, under_dark }` | `FormaAxis` | Source | `src/syntax.rs:44` |
| `ByTuple { selected, reads, at }` | `FormaByTuple` | Check | `src/trace.rs:33` |
| `Checked { name, role, kind, values, dials, reads, names, bases, by_tuple, fixed, pairs }` | `FormaChecked` | Check | `src/check.rs:26` |
| `Class { Live, Rebuild }` | `FormaClass` | Transaction | `src/session.rs:25` |
| `Class::name` | `forma_session_class` | Transaction | `src/session.rs:35` |
| `Component { name, params }` | `FormaComponent` | Source | `src/component.rs:14` |
| `Declaration { name }` | `FormaDeclaration` | Edit | `src/edit/declarations.rs:16` |
| `Declaration::is_dial` | `forma_declaration_is_dial` | Edit | `src/edit/declarations.rs:24` |
| `Declaration::set` | `forma_declaration_set` | Edit | `src/edit/declarations.rs:29` |
| `Design { name, axes, dials, tokens, exports, icons, components, params }` | `FormaDesign` | Source | `src/syntax.rs:9` |
| `Diagnostic { id, message, line, col }` | `FormaDiagnostic` | Folding | `src/lib.rs:68` |
| `Diagnostic::fmt` | `forma_diagnostic_fmt` | Folding | `src/lib.rs` |
| `Dial { name, kind, value, range, meta }` | `FormaDial` | Source | `src/syntax.rs:77` |
| `DialKind { Color, Length, Number }` | `FormaDialKind` | Source | `src/syntax.rs:55` |
| `DialKind::name` | `forma_dial_kind_name` | Source | `src/syntax.rs:66` |
| `EditNames` | `FormaEditNames` | Edit | `src/edit/declarations.rs:7` |
| `EditNames::parse` | `forma_edit_names_parse` | Edit | `src/edit/declarations.rs:54` |
| `EditNames::resolve` | `forma_edit_names_resolve` | Edit | `src/edit/declarations.rs:92` |
| `Edited { text, inverse }` | `FormaEdited` | Edit | `src/edit.rs:157` |
| `FORMAT` | `FORMA_FORMAT` | Folding | `src/ir.rs:9` |
| `FileEdit { edited, diff }` | `FormaFileEdit` | File | `src/file.rs:8` |
| `FileEdit::changed_lines` | `forma_changed_lines` | File | `src/file.rs:16` |
| `FileError { File, Design, Host }` | `FormaFileError` | File | `src/file.rs:30` |
| `FoldError { id, message }` | `FormaFoldError` | Check | `src/fold.rs:44` |
| `Folded { One, Pair, Host }` | `FormaFolded` | Check | `src/fold.rs:33` |
| `Folded::css` | `forma_folded_css` | Check | `src/fold.rs:159` |
| `Folding { design, tokens, icons, tuples, warnings }` | `FormaFolding` | Folding | `src/lib.rs:189` |
| `Folding::ir` | `forma_folding_ir` | Folding | `src/lib.rs:558` |
| `Folding::tuple` | `forma_folding_tuple` | Folding | `src/lib.rs:571` |
| `Folding::value` | `forma_folding_value` | Folding | `src/lib.rs:563` |
| `Half { Legacy, Wide }` | `FormaHalf` | Check | `src/fold.rs:12` |
| `Half::clip` | `forma_color_view(op: 13)` | Check | `src/fold.rs:125` |
| `Half::css` | `forma_color_view(op: 12)` | Check | `src/fold.rs:117` |
| `Half::wide` | `forma_color_view(op: 11)` | Check | `src/fold.rs:108` |
| `Host { Role, Platform }` | `FormaHost` | Check | `src/fold.rs:23` |
| `Icon { name, sf, material, svg, line, written, col }` | `FormaIcon` | Source | `src/icon.rs:16` |
| `Kind { Color, Length, Number, BoxShadow, TextShadow, Duration, Easing, Type, Family }` | `FormaKind` | Check | `src/measure.rs:19` |
| `Kind::name` | `forma_kind_name` | Check | `src/measure.rs:42` |
| `Kind::parse` | `forma_kind_parse` | Check | `src/measure.rs:57` |
| `Length { Px, Rem, Em, Named, Base }` | `FormaLength` | Check | `src/measure.rs:75` |
| `Length::css` | `forma_value(op: 40, tag: 9)` | Check | `src/measure.rs:93` |
| `MAX_AXES` | `FORMA_MAX_AXES` | Check | `src/bound.rs:46` |
| `MAX_REFERENCE_DEPTH` | `FORMA_MAX_REFERENCE_DEPTH` | Check | `src/bound.rs:41` |
| `MAX_RESIDUAL_ATOMS` | `FORMA_ATOMS` | Check | `src/residual.rs:18` |
| `MAX_TUPLES` | `FORMA_MAX_TUPLES` | Check | `src/check.rs:22` |
| `MAX_VALUE_BYTES` | `FORMA_VALUE_BYTES` | Source | `src/css.rs:31` |
| `MAX_VALUE_DEPTH` | `FORMA_VALUE_DEPTH` | Source | `src/css.rs:35` |
| `MAX_WHENS` | `FORMA_MAX_WHENS` | Check | `src/bound.rs:50` |
| `Op { SetDial, SetToken, UnsetTokenWhen, AddToken, RenameToken, RemoveToken, SetParam, UnsetParam, AddAxisValue, RemoveAxisValue, AddAxis, Restore }` | `FormaOp` | Edit | `src/edit.rs:25` |
| `Param { name, kind, value, range, meta }` | `FormaParam` | Source | `src/component.rs:23` |
| `Planned { files, changed, class, diff, synthetic, values }` | `FormaPlanned` | Transaction | `src/session.rs:46` |
| `Refused` | `FormaRefused` | Transaction | `src/session.rs:199` |
| `Residual { terms, px }` | `FormaResidual` | Check | `src/residual.rs:22` |
| `Residual::bare` | `forma_residual(op: 3)` | Check | `src/residual.rs:70` |
| `Residual::bases` | `forma_residual(op: 12)` | Check | `src/residual.rs:173` |
| `Residual::css` | `forma_residual(op: 13)` | Check | `src/residual.rs:237` |
| `Residual::fold` | `forma_residual(op: 14)` | Check | `src/residual.rs:199` |
| `Retention { bindable, computed, computed_measure, words, native_params, folded }` | `FormaRetention` | Transaction | `src/session.rs:101` |
| `Retention::keeps` | `forma_session_keeps` | Transaction | `src/session.rs:175` |
| `Retention::retain_native_params` | `forma_retain_native` | Transaction | `src/session.rs:127` |
| `Role { name, system, fallback, accent }` | `FormaRole` | Caller | `src/lib.rs:126` |
| `Shadow { inset, lengths, color }` | `FormaShadow` | Check | `src/shadow.rs:20` |
| `ShadowLength { Px, Base }` | `FormaShadowLength` | Check | `src/shadow.rs:33` |
| `ShadowLength::css` | `forma_shadow_view(op: 48)` | Check | `src/shadow.rs:42` |
| `ShadowLength::px` | `forma_shadow_view(op: 47)` | Check | `src/shadow.rs:51` |
| `Shadows { text, list }` | `FormaShadows` | Check | `src/shadow.rs:61` |
| `Shadows::bases` | `forma_shadow_view(op: 45)` | Check | `src/shadow.rs:93` |
| `Shadows::css` | `forma_shadow_view(op: 44)` | Check | `src/shadow.rs:70` |
| `Shadows::folded` | `forma_shadow_view(op: 46)` | Check | `src/shadow.rs:113` |
| `Synthetic { file, exprs, retention, params }` | `FormaSynthetic` | Caller | `src/session.rs:69` |
| `Synthetic::default` | `forma_synthetic_default` | Caller | `src/session.rs` |
| `TEXT_CONTRAST` | `FORMA_TEXT_CONTRAST` | Folding | `src/lib.rs:362` |
| `Token { name, kind, value, whens, meta }` | `FormaToken` | Source | `src/syntax.rs:92` |
| `Type { style, weight, size, leading, family }` | `FormaType` | Check | `src/typeface.rs:12` |
| `Type::css` | `forma_typeface(op: 33)` | Check | `src/typeface.rs:29` |
| `Type::longhands` | `forma_typeface(op: 34)` | Check | `src/typeface.rs:43` |
| `Value { Inherited, Color, Length, Number, Shadow, Duration, Easing, Type, Family }` | `FormaValue` | Check | `src/measure.rs:106` |
| `Value::color` | `forma_value(op: 39)` | Check | `src/measure.rs:160` |
| `Value::css` | `forma_value(op: 40)` | Check | `src/measure.rs:145` |
| `Value::kind` | `forma_value(op: 38)` | Check | `src/measure.rs:129` |
| `Vocab { roles, named_lengths, sizes, bases }` | `FormaVocab` | Caller | `src/lib.rs:141` |
| `Vocab::named_lengths` | `forma_vocab_named_lengths` | Caller | `src/lib.rs:168` |
| `When { conds, value, line, col }` | `FormaWhen` | Source | `src/syntax.rs:107` |
| `WhenLine` | `FormaWhenLine` | Edit | `src/edit.rs:21` |
| `apply` | `forma_apply` | Edit | `src/edit.rs:165` |
| `apply_all` | `forma_apply_all` | Edit | `src/edit.rs:467` |
| `apply_all_with` | `forma_apply_all_with` | Edit | `src/edit.rs:476` |
| `bounded_words` | `forma_bounded_words` | Folding | `src/lib.rs:103` |
| `check` | `forma_check` | Folding | `src/lib.rs:223` |
| `check_design` | `forma_check_design` | Folding | `src/lib.rs:229` |
| `check_design_cached` | `forma_check_design_cached` | Cache | `src/lib.rs:237` |
| `export` | `forma_export_*` | Folding | `src/lib.rs:20` |
| `export::BASELINES` | `FORMA_EXPORT_BASELINES` | Exchange | `src/export.rs:38` |
| `export::MARK` | `FORMA_EXPORT_MARK` | Exchange | `src/export.rs:34` |
| `export::digest` | `forma_export_digest` | Exchange | `src/export.rs:454` |
| `export::dtcg` | `forma_export_dtcg` | Exchange | `src/export.rs:279` |
| `export::is_own` | `forma_export_is_own` | Exchange | `src/export.rs:449` |
| `export::reimport` | `forma_export_reimport` | Exchange | `src/export/reimport.rs:60` |
| `export::reimport_against` | `forma_export_reimport_against` | Exchange | `src/export/reimport.rs:73` |
| `exports_names` | `forma_exports_names` | Folding | `src/lib.rs:523` |
| `fallback` | `forma_fallback` | Folding | `src/lib.rs:531` |
| `family_names` | `forma_family_names` | Check | `src/typeface.rs:285` |
| `format` | `forma_format` | Source | `src/fmt.rs:18` |
| `history` | `forma_history_*` | Folding | `src/lib.rs:27` |
| `history::Conflict { edit, now, why }` | `FormaHistoryConflict` | Transaction | `src/history.rs:216` |
| `history::Edit { what, name, when, before, after }` | `FormaHistoryEdit` | Transaction | `src/history.rs:47` |
| `history::Revert { ops, already, conflicts }` | `FormaHistoryRevert` | Transaction | `src/history.rs:227` |
| `history::What { Token, Param, Dial, Axis, Other }` | `FormaHistoryWhat` | Transaction | `src/history.rs:16` |
| `history::What::name` | `forma_history_what` | Transaction | `src/history.rs:33` |
| `history::edits` | `forma_history_edits` | Transaction | `src/history.rs:65` |
| `history::revert` | `forma_history_edits + forma_history_order` | Transaction | `src/history.rs:243` |
| `import` | `forma_import_*` | Folding | `src/lib.rs:29` |
| `import::Block { context, decls }` | `FormaBlock` | Exchange | `src/import/mod.rs:323` |
| `import::Counted { source, mapped, reported }` | `FormaCounted` | Exchange | `src/import/mod.rs:81` |
| `import::Deep { prelude, line, why }` | `FormaDeep` | Exchange | `src/import/mod.rs:342` |
| `import::DialChange { dial, value, from, impact }` | `FormaDialChange` | Exchange | `src/export_dials.rs:18` |
| `import::Impact { token, tuple, before, after }` | `FormaImpact` | Exchange | `src/export_dials.rs:31` |
| `import::Import { ops, offers, unmapped, counted, dials, pins, notes }` | `FormaImport` | Exchange | `src/import/mod.rs:30` |
| `import::Mapped { name, value, whens, kind }` | `FormaMapped` | Exchange | `src/import/mod.rs:113` |
| `import::Offer { role, token, ops, note }` | `FormaOffer` | Exchange | `src/import/mod.rs:53` |
| `import::Pin { token, when, follows }` | `FormaPin` | Exchange | `src/export_dials.rs:44` |
| `import::Unmapped { block, name, value, why, token }` | `FormaUnmapped` | Exchange | `src/import/mod.rs:66` |
| `import::WORK_LIMIT` | `FORMA_IMPORT_WORK_LIMIT` | Exchange | `src/budget.rs:17` |
| `import::astryx` | `forma_import_astryx_*` | Exchange | `src/import/mod.rs:19` |
| `import::astryx::import` | `forma_import_astryx_import`, `forma_theme_palette`, `forma_theme_carried` | Exchange | `src/import/astryx.rs:126` |
| `import::colour_literal` | `forma_import_colour_literal` | Exchange | `src/import/mod.rs:275` |
| `import::counted` | `forma_import_counted` | Exchange | `src/import/mod.rs:303` |
| `import::css_blocks` | `forma_css_read` | Exchange | `src/import/mod.rs:333` |
| `import::css_read` | `forma_css_read` | Exchange | `src/import/mod.rs:353` |
| `import::dtcg` | `forma_import_dtcg_*` | Exchange | `src/import/mod.rs:20` |
| `import::dtcg::import` | `forma_import_dtcg_import` | Exchange | `src/import/dtcg/plan.rs:24` |
| `import::dtcg::import_with` | `forma_import_dtcg_import_with` | Exchange | `src/import/dtcg/plan.rs:33` |
| `import::dtcg::pen` | `forma_import_dtcg_pen_*` | Exchange | `src/import/dtcg.rs:49` |
| `import::dtcg::pen::import_with` | `forma_import_dtcg_pen_import_with` | Exchange | `src/import/dtcg/pen.rs:740` |
| `import::dtcg::pen::import_within` | `forma_import_dtcg_pen_import_within` | Exchange | `src/import/dtcg/pen.rs:752` |
| `import::forma_name` | `forma_import_name` | Exchange | `src/import/mod.rs:92` |
| `import::marks_of` | `forma_import_marks_of` | Exchange | `src/export_dials.rs:437` |
| `import::measure_work` | `forma_import_measure_work` | Exchange | `src/budget.rs:61` |
| `import::reconcile` | `forma_import_reconcile` | Exchange | `src/import/mod.rs:129` |
| `import::shadcn` | `forma_import_shadcn_*` | Exchange | `src/import/mod.rs:25` |
| `import::shadcn::import` | `forma_import_shadcn_import`, `forma_theme_fates`, `forma_theme_select`, `forma_theme_drafts`, `forma_theme_radius` | Exchange | `src/import/shadcn.rs:121` |
| `import::tailwind` | `forma_theme_*` | Exchange | `src/import/mod.rs:26` |
| `import::tailwind::import` | `forma_theme_slots`, `forma_theme_cascade`, `forma_theme_owners`, `forma_theme_expand`, `forma_theme_compose` | Exchange | `src/import/tailwind.rs:279` |
| `import::tailwind::import_with` | `forma_theme_slots`, `forma_theme_cascade`, `forma_theme_owners`, `forma_theme_expand`, `forma_theme_compose` | Exchange | `src/import/tailwind.rs:284` |
| `import::unfolded` | `forma_import_unfolded` | Exchange | `src/import/mod.rs:252` |
| `is_name` | `forma_is_name` | Source | `src/lex.rs:238` |
| `over_name` | `forma_over_name` | Folding | `src/lib.rs:218` |
| `own_digest` | `forma_own_digest` | Exchange | `src/export_batch.rs:407` |
| `params` | `forma_params_*` | Folding | `src/lib.rs:34` |
| `params::Index` | `FormaParamsIndex` | Source | `src/params.rs:110` |
| `params::Index::named` | `forma_param_lookup` | Source | `src/params.rs:142` |
| `params::Index::new` | `forma_params_index` | Source | `src/params.rs:118` |
| `params::LINE` | `FORMA_PARAM_LINE` | Source | `src/params.rs:40` |
| `params::NONE` | `empty eight-count parameter packet` | Source | `src/params.rs:68` |
| `params::Param { token, full, kind, default, from_design }` | `FormaParamsParam` | Source | `src/params.rs:15` |
| `params::Param::short` | `forma_param_short` | Source | `src/params.rs:31` |
| `params::Params { list, components, joined, joined_icons }` | `FormaParams` | Source | `src/params.rs:45` |
| `params::Params::is_empty` | `forma_params_empty` | Source | `src/params.rs:62` |
| `params::Unnamed { Unknown, Ambiguous }` | `FormaParamsUnnamed` | Source | `src/params.rs:77` |
| `params::called` | `forma_params_called` | Source | `src/params.rs:91` |
| `params::laid` | `forma_params_laid` | Source | `src/params.rs:219` |
| `params::named` | `forma_param_lookup` | Source | `src/params.rs:160` |
| `parse` | `forma_parse` | Source | `src/syntax.rs:119` |
| `plan` | `forma_session_file + forma_session_synthetic + forma_session_delta + forma_session_structure` | Transaction | `src/session.rs:206` |
| `ratio` | `forma_ratio` | Folding | `src/lib.rs:483` |
| `set_token_file` | `forma_file_step + forma_write_step` | File | `src/file.rs:69` |
| `set_token_file_with` | `forma_file_step` | File | `src/file.rs:41` |
| `tokens` | `forma_tokens_*` | Folding | `src/lib.rs:40` |
| `tokens::Color` | `FormaTokensKind.tag=0` | Caller | `src/tokens.rs:25` |
| `tokens::Font { size, weight, italic, line_height, family }` | `FormaTokensFont` | Caller | `src/tokens.rs:41` |
| `tokens::Length` | `FormaTokensKind.tag=1` | Caller | `src/tokens.rs:29` |
| `tokens::Number` | `FormaTokensKind.tag=2` | Caller | `src/tokens.rs:33` |
| `tokens::Token { name }` | `FormaTokensToken` | Caller | `src/tokens.rs:7` |
| `tokens::Token::new` | `forma_tokens_token_new` | Caller | `src/tokens.rs:15` |
| `tokens::Type` | `FormaTokensKind.tag=3` | Caller | `src/tokens.rs:37` |
| `traced` | `forma_traced` | Check | `src/trace.rs:14` |
| `undo` | `forma_undo` | Edit | `src/edit.rs:171` |
| `white_over` | `forma_white_over` | Folding | `src/lib.rs:460` |
| `within_bounds` | `forma_within_bounds` | Folding | `src/lib.rs:211` |
| `write_file` | `forma_write_step` | File | `src/file.rs:92` |

## Reproduce

Run `./check.sh` for the combined check or `./check.sh bench` for
nine paired samples and peak resident memory. Supply LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE
through the environment. Use the Rust toolchain from the reference.
If LANE_ROOT is set, the launcher sources its lane-env.sh and defaults
RUST_TREE to its rust directory. It takes a scratch snapshot under
CARGO_TARGET_DIR for the duration of each check. The committed
[identity file](oracle/identity.json) binds the 76 Rust sources, lock,
workspace manifest and toolchain to the reference. A local compiler
pin comes from K_PIN, LASER_PIN, COMPILER_PIN or KPORT/compiler-pin in that order. For a
standalone audit with no declared pin, identical binary hashes recover
the recorded commit. A different binary is identified by its digest.
`python3 oracle/production.py` emits core alone. Supply a group name to
include that group and every preceding group in manifest order. Use
`python3 oracle/production.py all` for the whole landed library. These
commands need only Python and the Forma directory. They read no Rust tree.

The combined runner validates [group assignments](GROUPS.tsv), probes the shared records,
runs each landed check in a scratch copy in dependency order, and verifies
and archives the combined production sources. Core integration evidence
covers only the files listed in its bypass list. Group checks and the
combined library have separate results in the combined section.
It projects the pinned Cargo workspace to Forma and contract-lower
and removes only other members' dev dependencies to avoid unrelated
uncached Git sources. Cargo runs offline and locked. The timing and test
builds use release with LTO off. The native library uses the system archiver. The runner records
the Rust compiler, checks the K pin for drift, and separately runs
the three ignored full-width dependent cases in a single thread.
See [evidence](evidence.json) for the exact commands, pins and counts.

## Native mutation audit

With kmutate on PATH, `./check.sh audit` reruns the separate fixed-seed
campaign against the committed K vector readers. Each command operates
on an independent copy, runs its unchanged control first and samples
40 faults per implementation file. The regular check retains its own
three-arm replay and all 80 targeted mutations. See the
[raw campaign](oracle/mutation-audit.tsv), [counts](oracle/mutation-audit.json)
and [equivalence explanations](mutation-survivors.tsv).

## Core entry points

The scalar scanner accepts UTF-8 bytes. A span is half-open, measured
in bytes. The caller owns storage and the K producers decide which
prefix is valid. They never keep borrowed text or pointers.

| Entry after `forma_` | Input and result |
|---|---|
| is_ident, is_name | One byte slice. The ASCII grammar rejects invalid UTF-8 as well. |
| split_comment | Return the comment start or the source length. |
| split_top | Take the separator scalar. Low word ends the left part, high word begins the right. All ones minus one means absent. |
| words, lines | Return the required number of rows. Each word has start and end. Each line has tag, start, end, indent, line and column. Tag 1 requests indent_words. If short, retry with the required capacity before publishing. The split and row interfaces reserve u64 max for invalid UTF-8. |
| unquote, tight_equals, indent_words | Low word holds the byte count, high word 0 for success, 1 for error text, 2 for requested capacity, 3 for invalid input. |
| rewrite_request, rewrite_append, previous | Starting at zero, request the next name span. Supply the unmatched prefix and actual callback answer to append. Resume after the span with the previous output scalar. A span at the end flushes the tail. |
| subset, selector_limit | The cursor is a u32 slice. Set first for a new search. Read 1 as a new pick, 0 as exhaustion, 2 as short storage, 3 as a malformed continuation. The reimport consumer applies the search limit. |
| work_begin, work_end, work_left, import_measure_work | Borrow four zero-initialized u64 cells per job. Enter and leave nested scopes in order. Save the remaining units at entry and measure before leaving. |
| spend, spent, work_message | Status 0 accepts, 1 refuses and 2 rejects a malformed loan. Read the latched refusal separately from the remaining credit. |
| size, copy_charge, tree | Consume preorder triples of node kind, payload length or child count, and key length. Charge before publishing an object. An adapter projects the borrowed serde tree into triples. |
| param_name, role_spelling | Check a component name or prefixed role. The role body follows the seven-byte prefix. |
| conds_key, same_conds | Borrow concatenated key and value bytes, triples of offsets and a writable index permutation. For comparison concatenate both inputs and pass the first pair count. |
| parse | Borrow source plus writable line rows, word offsets, temporary bytes and an output buffer. |
| format | As for parse, with an additional private tape loan. Reparse the proposed output before publishing. |
| value_with | Supply the declaration text, new value, dial flag, word offsets, temporary bytes and output loan. |
| dial_kind_name | Write the name of a dial kind from its ordinal. |

## Parsing and formatting

Use the shared lexer and grammar together in a single source for the
private helper calls. The ABI uses scalar and slice arguments. For
parse, format and value_with the upper 32 bits report success (0),
diagnostics (1), short storage (2) or invalid UTF-8 (3). The lower
32 bits give the published byte count. Grow scratch and retry on 2.
Reserve six line words per nonempty lexical row, one word per byte
plus one, and temporary bytes for the larger of 48 and the source
length. Formatting needs space for the second parse too.

The parser writes one record per accepted declaration in source order,
or just the ordered diagnostics. Each starts with four little-endian
u32s giving total size, tag, line and column. Tags 1 through 11 identify
the header, axis, dial, theme token, icon, param value, exports marker,
component, component param, export and when. Length-prefixed text and
positions are inline. A missing kind uses u32 max. Tag 7 distinguishes
an empty exports block from an absent one. Errors 100 through 105
carry header, indentation, block, syntax, component or formatter text
through the end of the record. The [Rust reader](oracle/adapter/syntax.rs)
restores typed values. This is a transfer representation. It leaves
every shared record name and layout unchanged.

## What runs today

K implements lexical analysis, subsets, import work, grammar and formatting in
`core/`. The scratch adapter replaces the production bodies of lex.rs,
selectors.rs, budget.rs, syntax.rs, component.rs and fmt.rs. The
parser writes the design in K and the formatter owns layout, edit
replacements, reparsing and the publication decision. The adapter
retains public Rust shapes, conversions,
thread-local storage for the borrowed job cells, closure calls, and
projection of existing serde trees. The byte buffers, iterator loan,
typed Vec and String results at the Rust API remain caller allocations.
K owns the scan, order, status, positions, continuation, accounting and
publication decisions for these operations. The [values check](values/README.md) builds a second adapter over that
core, including CSS, motion, typeface, residuals, quantities and shadows.
The [color check](color/NOTES.md) adds color and icon operations and parameter layout.
The [semantic checker](check/NOTES.md) uses K for selection, inference,
dependency tracking, value requests, influence, caching and diagnostics.
The [folding group](folding/NOTES.md) adds diagnostics, check and cache
dispatch, fallbacks, contrast, query projections and IR. Its 20 bindings
also have individual early-return checks. The [edit writer](edit/NOTES.md)
implements operation batches, lookup, undo and parameter changes. The [transaction group](transactions/NOTES.md)
adds version comparison, inverse planning, native parameter closure,
multi-file planning, diff and file publication requests.
The [exchange group](exchange/NOTES.md) adds CSS and JSON readers,
theme selection, alias resolution, reconciliation, role reachability,
joint kind checks and landing decisions. The [theme group](themes/NOTES.md)
adds Astryx, shadcn and Tailwind through K in its integrated build.
The [DTCG reader](dtcg/NOTES.md) supplies definitions and layers.
The DTCG planner, Pencil reader and export still execute in Rust.
The host supplies filesystem calls and callback results. Suite credit stays tied to
the bypass list in each evidence file.

The core runner executes the public Rust oracle and imports the original
private modules by path into the scratch examples. It re-harvests the
recorded hex vectors on every full run. No source fixture is rewritten.
Native consumers stage the flat sibling graph in scratch. The runner
adds a stronger no_alloc claim to the staged decimal digit helper for
the caller's Lean proof. Source copies in vendor remain unchanged.
The three-arm replay, foreign ABI and Wasm use one deterministic join.
See [research](research.md) for the comparison and limitations.

| Core checkpoint scaffolding | Handwritten lines |
|---|---:|
| Rust adapter including the 25-line shared JSON projection | 427 |
| Other Rust examples, K replay and smoke entry, Python and Node runner | 1954 |
| Shell launcher | 11 |

| Transaction scaffolding | Handwritten lines |
|---|---:|
| Rust boundary and host adapter | 347 |
| Packet projection, Rust examples and debug generator | 621 |
| K replay | 392 |
| Python setup and comparison | 124 |
| Shell launcher | 14 |

The transaction projection also reuses the checker design and typed
value projections and the color group's color encoding. The numbers
above count new source under transactions only.

| Exchange scaffolding | Handwritten lines |
|---|---:|
| Rust boundary and callback adapter | 652 |
| Input packets, Rust examples and stress tests | 857 |
| K replay | 1442 |
| Python setup, call comparison and binding checks | 226 |
| Shell launcher | 14 |

Exchange also reuses the checker design projection, transaction
wire helpers and operation reader. These counts cover new source in
exchange only.

| Themes scaffolding | Handwritten lines |
|---|---:|
| Rust boundary and callback adapter | 558 |
| Input packets, Rust examples and stress tests | 1216 |
| K replay | 650 |
| Python setup, case transcripts and binding checks | 478 |
| Shell launcher | 14 |

Themes uses the exchange packets and checker design loan. The table
counts the additional source under themes only.

| Shared interface tests | Handwritten lines |
|---|---:|
| K sibling probes and boundary tests | 881 |
| Rust input and callback oracles | 197 |
| Python and JavaScript verification, vendoring, callback replay and shell launcher | 925 |

See [EXPORTS.md](EXPORTS.md) for stable shared K imports and
[SEAMS.tsv](SEAMS.tsv) for the consumers of each interface.
Run `./shared/check.sh` for the imported APIs. The
[direct checker](EXPORTS.md#running-the-checker-for-lower) takes the
materialized design and selected ID, does its own parameter layout and
publishes values, icons and diagnostics. The test checks all three
overrides plus 31 whole tables against stock. Run `./shared/check.sh probe`
for this comparison alone. The generated
`shared/test_probe.lsrk` is excluded from handwritten counts. Run `./shared/check.sh lower` alongside contract/lower for its
design arena consumer and `./shared/check.sh cli` with contract/cli
for its cache integration. The DTCG and Pen transfer journal retains
the caller’s baseline across provider calls. The themes integration check compares the stock
Rust probes with K-materialized inputs in the K-backed checker. Use `python3 oracle/vendor.py "$dst"`
to stage the parser, checker and public modules. The combined build includes the
shared modules on both native64 and wasm32.

Counts exclude generated bindings, vector data, the Cargo lockfile and
vendored dependencies. Scaffolding contributes zero ported rows.

### DTCG reader and tuple resolver

Run `./dtcg/check.sh` for the [reader and resolver](dtcg/NOTES.md).
The harness checks the private DTCG functions independently of the
public import. See [evidence.json](dtcg/evidence.json) for scope.

The slice adds 696 lines of Rust input and result generation,
1043 of K replay and boundary tests, 158 of Python and shell glue
and 271 of Rust conversion code. It reuses the themes JSON projection.
The adapter converts complete packets to the planner's Rust records.
Pen still populates its own records in Rust.
