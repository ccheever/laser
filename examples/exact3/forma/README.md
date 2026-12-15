# Exact Forma in Laser K

Experimental port of `exact-forma` at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The [plan](PLAN.md) assigns all 53 source and 23 test files. The lead
implements the core group. [Coverage](coverage.csv) distinguishes working
K from the interface below. All unimplemented logic and state remain Rust.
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
denotes a function prefix. See coverage.csv for implementation status.

| Public Rust item | K counterpart | Owner | Definition |
|---|---|---|---|
| `At { value, line, col }` | `FormaAt` | Source | `src/syntax.rs:33` |
| `Atom { Base, Min, Max, Clamp }` | `FormaAtom` | Check | `src/residual.rs:31` |
| `Axis { name, values, under_dark }` | `FormaAxis` | Source | `src/syntax.rs:44` |
| `ByTuple { selected, reads, at }` | `FormaByTuple` | Check | `src/trace.rs:33` |
| `Checked { name, role, kind, values, dials, reads, names, bases, by_tuple, fixed, pairs }` | `FormaChecked` | Check | `src/check.rs:26` |
| `Class { Live, Rebuild }` | `FormaClass` | Transaction | `src/session.rs:25` |
| `Class::name` | `forma_class_name` | Transaction | `src/session.rs:35` |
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
| `FileEdit::changed_lines` | `forma_file_edit_changed_lines` | File | `src/file.rs:16` |
| `FileError { File, Design, Host }` | `FormaFileError` | File | `src/file.rs:30` |
| `FoldError { id, message }` | `FormaFoldError` | Check | `src/fold.rs:44` |
| `Folded { One, Pair, Host }` | `FormaFolded` | Check | `src/fold.rs:33` |
| `Folded::css` | `forma_folded_css` | Check | `src/fold.rs:159` |
| `Folding { design, tokens, icons, tuples, warnings }` | `FormaFolding` | Folding | `src/lib.rs:189` |
| `Folding::ir` | `forma_folding_ir` | Folding | `src/lib.rs:558` |
| `Folding::tuple` | `forma_folding_tuple` | Folding | `src/lib.rs:571` |
| `Folding::value` | `forma_folding_value` | Folding | `src/lib.rs:563` |
| `Half { Legacy, Wide }` | `FormaHalf` | Check | `src/fold.rs:12` |
| `Half::clip` | `forma_half_clip` | Check | `src/fold.rs:125` |
| `Half::css` | `forma_half_css` | Check | `src/fold.rs:117` |
| `Half::wide` | `forma_half_wide` | Check | `src/fold.rs:108` |
| `Host { Role, Platform }` | `FormaHost` | Check | `src/fold.rs:23` |
| `Icon { name, sf, material, svg, line, written, col }` | `FormaIcon` | Source | `src/icon.rs:16` |
| `Kind { Color, Length, Number, BoxShadow, TextShadow, Duration, Easing, Type, Family }` | `FormaKind` | Check | `src/measure.rs:19` |
| `Kind::name` | `forma_kind_name` | Check | `src/measure.rs:42` |
| `Kind::parse` | `forma_kind_parse` | Check | `src/measure.rs:57` |
| `Length { Px, Rem, Em, Named, Base }` | `FormaLength` | Check | `src/measure.rs:75` |
| `Length::css` | `forma_length_css` | Check | `src/measure.rs:93` |
| `MAX_AXES` | `FORMA_MAX_AXES` | Check | `src/bound.rs:46` |
| `MAX_REFERENCE_DEPTH` | `FORMA_MAX_REFERENCE_DEPTH` | Check | `src/bound.rs:41` |
| `MAX_RESIDUAL_ATOMS` | `FORMA_MAX_RESIDUAL_ATOMS` | Check | `src/residual.rs:18` |
| `MAX_TUPLES` | `FORMA_MAX_TUPLES` | Check | `src/check.rs:22` |
| `MAX_VALUE_BYTES` | `FORMA_MAX_VALUE_BYTES` | Source | `src/css.rs:31` |
| `MAX_VALUE_DEPTH` | `FORMA_MAX_VALUE_DEPTH` | Source | `src/css.rs:35` |
| `MAX_WHENS` | `FORMA_MAX_WHENS` | Check | `src/bound.rs:50` |
| `Op { SetDial, SetToken, UnsetTokenWhen, AddToken, RenameToken, RemoveToken, SetParam, UnsetParam, AddAxisValue, RemoveAxisValue, AddAxis, Restore }` | `FormaOp` | Edit | `src/edit.rs:25` |
| `Param { name, kind, value, range, meta }` | `FormaParam` | Source | `src/component.rs:23` |
| `Planned { files, changed, class, diff, synthetic, values }` | `FormaPlanned` | Transaction | `src/session.rs:46` |
| `Refused` | `FormaRefused` | Transaction | `src/session.rs:199` |
| `Residual { terms, px }` | `FormaResidual` | Check | `src/residual.rs:22` |
| `Residual::bare` | `forma_residual_bare` | Check | `src/residual.rs:70` |
| `Residual::bases` | `forma_residual_bases` | Check | `src/residual.rs:173` |
| `Residual::css` | `forma_residual_css` | Check | `src/residual.rs:237` |
| `Residual::fold` | `forma_residual_fold` | Check | `src/residual.rs:199` |
| `Retention { bindable, computed, computed_measure, words, native_params, folded }` | `FormaRetention` | Transaction | `src/session.rs:101` |
| `Retention::keeps` | `forma_retention_keeps` | Transaction | `src/session.rs:175` |
| `Retention::retain_native_params` | `forma_retention_retain_native_params` | Transaction | `src/session.rs:127` |
| `Role { name, system, fallback, accent }` | `FormaRole` | Caller | `src/lib.rs:126` |
| `Shadow { inset, lengths, color }` | `FormaShadow` | Check | `src/shadow.rs:20` |
| `ShadowLength { Px, Base }` | `FormaShadowLength` | Check | `src/shadow.rs:33` |
| `ShadowLength::css` | `forma_shadow_length_css` | Check | `src/shadow.rs:42` |
| `ShadowLength::px` | `forma_shadow_length_px` | Check | `src/shadow.rs:51` |
| `Shadows { text, list }` | `FormaShadows` | Check | `src/shadow.rs:61` |
| `Shadows::bases` | `forma_shadows_bases` | Check | `src/shadow.rs:93` |
| `Shadows::css` | `forma_shadows_css` | Check | `src/shadow.rs:70` |
| `Shadows::folded` | `forma_shadows_folded` | Check | `src/shadow.rs:113` |
| `Synthetic { file, exprs, retention, params }` | `FormaSynthetic` | Caller | `src/session.rs:69` |
| `Synthetic::default` | `forma_synthetic_default` | Caller | `src/session.rs` |
| `TEXT_CONTRAST` | `FORMA_TEXT_CONTRAST` | Folding | `src/lib.rs:362` |
| `Token { name, kind, value, whens, meta }` | `FormaToken` | Source | `src/syntax.rs:92` |
| `Type { style, weight, size, leading, family }` | `FormaType` | Check | `src/typeface.rs:12` |
| `Type::css` | `forma_type_css` | Check | `src/typeface.rs:29` |
| `Type::longhands` | `forma_type_longhands` | Check | `src/typeface.rs:43` |
| `Value { Inherited, Color, Length, Number, Shadow, Duration, Easing, Type, Family }` | `FormaValue` | Check | `src/measure.rs:106` |
| `Value::color` | `forma_value_color` | Check | `src/measure.rs:160` |
| `Value::css` | `forma_value_css` | Check | `src/measure.rs:145` |
| `Value::kind` | `forma_value_kind` | Check | `src/measure.rs:129` |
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
| `history::What::name` | `forma_history_what_name` | Transaction | `src/history.rs:33` |
| `history::edits` | `forma_history_edits` | Transaction | `src/history.rs:65` |
| `history::revert` | `forma_history_revert` | Transaction | `src/history.rs:243` |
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
| `import::astryx::import` | `forma_import_astryx_import` | Exchange | `src/import/astryx.rs:126` |
| `import::colour_literal` | `forma_import_colour_literal` | Exchange | `src/import/mod.rs:275` |
| `import::counted` | `forma_import_counted` | Exchange | `src/import/mod.rs:303` |
| `import::css_blocks` | `forma_import_css_blocks` | Exchange | `src/import/mod.rs:333` |
| `import::css_read` | `forma_import_css_read` | Exchange | `src/import/mod.rs:353` |
| `import::dtcg` | `forma_import_dtcg_*` | Exchange | `src/import/mod.rs:20` |
| `import::dtcg::import` | `forma_import_dtcg_import` | Exchange | `src/import/dtcg/plan.rs:24` |
| `import::dtcg::import_with` | `forma_import_dtcg_import_with` | Exchange | `src/import/dtcg/plan.rs:33` |
| `import::dtcg::pen` | `forma_import_dtcg_pen_*` | Exchange | `src/import/dtcg.rs:49` |
| `import::dtcg::pen::import_with` | `forma_import_dtcg_pen_import_with` | Exchange | `src/import/dtcg/pen.rs:740` |
| `import::dtcg::pen::import_within` | `forma_import_dtcg_pen_import_within` | Exchange | `src/import/dtcg/pen.rs:752` |
| `import::forma_name` | `forma_import_forma_name` | Exchange | `src/import/mod.rs:92` |
| `import::marks_of` | `forma_import_marks_of` | Exchange | `src/export_dials.rs:437` |
| `import::measure_work` | `forma_import_measure_work` | Exchange | `src/budget.rs:61` |
| `import::reconcile` | `forma_import_reconcile` | Exchange | `src/import/mod.rs:129` |
| `import::shadcn` | `forma_import_shadcn_*` | Exchange | `src/import/mod.rs:25` |
| `import::shadcn::import` | `forma_import_shadcn_import` | Exchange | `src/import/shadcn.rs:121` |
| `import::tailwind` | `forma_import_tailwind_*` | Exchange | `src/import/mod.rs:26` |
| `import::tailwind::import` | `forma_import_tailwind_import` | Exchange | `src/import/tailwind.rs:279` |
| `import::tailwind::import_with` | `forma_import_tailwind_import_with` | Exchange | `src/import/tailwind.rs:284` |
| `import::unfolded` | `forma_import_unfolded` | Exchange | `src/import/mod.rs:252` |
| `is_name` | `forma_is_name` | Source | `src/lex.rs:238` |
| `over_name` | `forma_over_name` | Folding | `src/lib.rs:218` |
| `own_digest` | `forma_own_digest` | Exchange | `src/export_batch.rs:407` |
| `params` | `forma_params_*` | Folding | `src/lib.rs:34` |
| `params::Index` | `FormaParamsIndex` | Source | `src/params.rs:110` |
| `params::Index::named` | `forma_params_index_named` | Source | `src/params.rs:142` |
| `params::Index::new` | `forma_params_index_new` | Source | `src/params.rs:118` |
| `params::LINE` | `FORMA_PARAMS_LINE` | Source | `src/params.rs:40` |
| `params::NONE` | `FORMA_PARAMS_NONE` | Source | `src/params.rs:68` |
| `params::Param { token, full, kind, default, from_design }` | `FormaParamsParam` | Source | `src/params.rs:15` |
| `params::Param::short` | `forma_params_param_short` | Source | `src/params.rs:31` |
| `params::Params { list, components, joined, joined_icons }` | `FormaParams` | Source | `src/params.rs:45` |
| `params::Params::is_empty` | `forma_params_params_is_empty` | Source | `src/params.rs:62` |
| `params::Unnamed { Unknown, Ambiguous }` | `FormaParamsUnnamed` | Source | `src/params.rs:77` |
| `params::called` | `forma_params_called` | Source | `src/params.rs:91` |
| `params::laid` | `forma_params_laid` | Source | `src/params.rs:219` |
| `params::named` | `forma_params_named` | Source | `src/params.rs:160` |
| `parse` | `forma_parse` | Source | `src/syntax.rs:119` |
| `plan` | `forma_plan` | Transaction | `src/session.rs:206` |
| `ratio` | `forma_ratio` | Folding | `src/lib.rs:483` |
| `set_token_file` | `forma_set_token_file` | File | `src/file.rs:69` |
| `set_token_file_with` | `forma_set_token_file_with` | File | `src/file.rs:41` |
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
| `write_file` | `forma_write_file` | File | `src/file.rs:92` |

## Reproduce

From this directory run `./check.sh` with the lane environment, or
`./check.sh bench` for nine paired samples and peak resident memory.
The runner sources lane-env.sh and keeps artifacts under scratch.
It projects the pinned Cargo workspace to Forma and contract-lower
and removes only other members' dev dependencies to avoid unrelated
uncached Git sources. Cargo runs offline and locked. The timing and test
builds use release with LTO off. LLVM ar supplies deterministic archives.
See [evidence](evidence.json) for the exact commands, pins and counts.
