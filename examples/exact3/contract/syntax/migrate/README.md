# Contract syntax migration

This group owns the three paths in coverage.csv. The source order in
sources.txt follows the [crate plan](../PLAN.md). Run `./check.sh` with
the pinned tools, RUST_TREE and scratch directories from PORTING.md.
Use `./check.sh build` for the K-only build and `./check.sh bench` for
paired samples of the same migration inputs. Shipping Rust stays in place.

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| migrate::is_slate_legacy | cs_is_slate_legacy | Exact UTF-8 ID comparison in K |
| migrate::is_retired | cs_is_retired | K predicate shared with cursor |
| migrate::Edit, Edit::new | CsRepairRange, cs_mg_edit | Parser owns the original spans and text. K constructs the ordered replacement stream on receipt. |
| migrate::retired_edits | cs_retired_edits | K clamps UTF-8 offsets and publishes stable byte ranges and replacement references |
| migrate::apply_edits, apply_edits_with | cs_apply_edits | K stages source, replacements and ordered output/input boundary pairs |
| migrate::migrate | cs_migrate | K schedules parser and formatter requests, filters errors, chooses projection and validates the result before publication |
| migrate::press::rewrite | cs_mg_press | K traverses the borrowed file, resolves styles, computes held scales, stages list and paint edits and owns conflicts |

The adapter supplies the other groups' parser, lexer, expression-end,
Slate origin, optional-type and formatting services. The format group
has yet to land. Only the original Rust services outside these paths
may answer those requests in the integrated check. Inputs are immutable.
Callers lend disjoint backing slices, keep each generation alive while
it is read and consume only the returned prefixes. K owns temporary
arenas and logical lengths. Refusal drops pending output. A trap discards
the attempt with unknown charge. Retry starts with fresh lengths.

The primary baseline is elapsed time per full call on the harvested
migration corpus including adapter conversions. Alternate optimized
stock and integrated calls, check all answers first and retain raw pairs
and process peak memory. This is a shared-machine baseline.
