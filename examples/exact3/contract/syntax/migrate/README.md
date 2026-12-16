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

## Calling the migration pass

The migration service loop starts with reply 0. On each turn it receives
the previous request number and concatenated UTF-8 diagnostic IDs with
exclusive ends. It returns a request for parsing with edits (1), Slate
rewrite (2), application (3), corrected parse (4), press rewrite (5),
optional shortening (6), formatting (7), validation (8), repair projection
(9) or Slate projection (10). Only 11 publishes errors and 12 publishes
text. Three state words carry Slate mode, the retained error count and
whether edits changed the source. The keep buffer holds error indices in
parser order. The adapter owns the Rust result values and converts
boundary pairs into the format group's Boundaries object.

Spans arrive in five words per edit, with first line and column, final
line and exclusive end column, and byte length into a concatenated text
loan. The returned retired-edit stream uses four words per row, original
and replacement half-open ranges. A nonempty visitor records the origin,
both boundaries of every edit and the end. No edits means no marks.

The press entry consumes a synchronous projection of a single checked
File and token stream. The Rust bridge serializes the AST in preorder,
including structural nodes, without choosing targets. All word offsets
and text ranges belong to that projection. Only a parser may supply it.

* Owner rows have 11 words. Kind (style, element, structural), parent
  word offset or CS_NONE, name byte range, line, col, end_col, attribute
  word range and positional word range. Each positional uses line and col.
* Attribute rows have 16 words. Name byte range, name line and columns,
  expression kind, four payload words, literal line and columns, last
  token line and column (zero if absent) and source ID. The payload holds
  f64 bits, string or identifier ranges, or two ternary identifier ranges
  with CS_NONE for non-identifiers. K decides which values qualify.
* Tokens have seven words. Line, columns, kind, raw presence, and the
  requested value end's line and end column. K asks for that parser
  result by token index. It rebuilds its private staging on each reply.
  Status 0 publishes the text length, 1 requests the parser, 2 publishes
  a message length and attribute offset, and 3 requests a larger loan.
  CS_NONE signals a violated input contract or storage refusal. Callers
  discard all destination bytes on failure or retry.

## Checks

The first line of check.sh output identifies its scratch directory.
The normal command rebuilds the Rust reference, compares the committed
calls and IDs, regenerates private replies in a separate observation
tree, tests K, runs the adapter and mutates each implementation file.
A fresh evidence.json goes to that directory and this group. The join
selects lex, tree, members, cursor and migrate. The native binding and
three-arm tests use the complete reachable declarations extracted from
the join. Wasm runs these and the imported graph separately. The adapter
replaces both Rust source files only in scratch. All Cargo tests stay
unchanged. Bypass faults exist only in a separate binding for negative
controls. The benchmark has no fault injection.

The 756 production K lines depend on the shared declarations and the
lead's existing base snapshot. Scaffolding is excluded from coverage.
The adapter has 237 Rust lines and seven shell lines. The rest of
oracle/ has 770 lines of harness and replay code, excluding the three
vector files. The check.sh driver has 58 lines. Inputs and public results are in calls and ids. Observed
private frames are in observed.jsonl. These come from a second scratch
build that adds observation points. All fields are compared byte for
byte before replay.
