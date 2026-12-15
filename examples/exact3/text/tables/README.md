# Unicode tables for Exact3

Experimental K counterpart of `exact-text-tables` at Exact3
`fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`. Shipping Rust stays in place.

## Interface and ownership

K owns immutable Unicode 18.0.0 data for the module lifetime. The build
transcribes the four pinned generated files' literal data into private K
byte strings. K owns bit extraction, both trie layouts, tag selection,
signed glyph deltas, extension ranges, and byte accounting. No allocator,
mutable cache, initialization call, charge, cancellation or cleanup is
needed. Each caller owns its scalar arguments and the result on return.
The host discards any result on ABI failure. Rust supplies the oracle and integration scaffolding.

A Rust `char` becomes a Unicode scalar `cp: u32`. `tt_is_scalar(cp)` rejects
surrogates and values above 0x10ffff. For those inputs predicates are false,
extension count is zero and other lookups return `TT_INVALID` (0xffffffff).
Every enum variant V maps to a named K constant with the prefix below and
the original spelling and discriminant, widened to u32. Values can be
copied, compared and used as integer keys. Variant names drive the UCD
test. No host enum representation or reference escapes.

| Rust item | K counterpart | Owner and result |
| --- | --- | --- |
| UNICODE_VERSION | TT_UNICODE_VERSION, tt_unicode_version_byte(i) | K UTF-8 bytes, TT_INVALID past end |
| LineBreakClass | TT_LB_V | K tags |
| EastAsianWidth | TT_EA_V | K tags |
| BidiClass | TT_BC_V | K tags |
| GraphemeBreakClass | TT_GCB_V | K tags |
| IndicConjunctBreak | TT_INCB_V | K tags |
| Script | TT_SC_V | K tags |
| BidiBracketType | TT_BRACKET_Open, TT_BRACKET_Close | K tags 1, 2 |
| line_break_class | tt_line_break_class(cp) | K raw class before LB1 |
| east_asian_width | tt_east_asian_width(cp) | K width |
| is_extended_pictographic | tt_is_extended_pictographic(cp) | K bool |
| is_unassigned_cn | tt_is_unassigned_cn(cp) | K bool |
| is_pi_or_pf | tt_is_pi_or_pf(cp) | K bool |
| is_mn_or_mc | tt_is_mn_or_mc(cp) | K bool |
| indic_conjunct_break | tt_indic_conjunct_break(cp) | K Indic tag |
| bidi_class | tt_bidi_class(cp) | K bidi tag |
| bidi_bracket | tt_bidi_bracket(cp) | K `(partner << 2) OR kind`, zero for None |
| bidi_mirroring_glyph | tt_bidi_mirroring_glyph(cp) | K scalar, zero for None (no U+0000 target at this pin) |
| grapheme_break_class | tt_grapheme_break_class(cp) | K grapheme tag |
| script | tt_script(cp) | K script tag |
| script_extensions | tt_script_extensions_len(cp), tt_script_extension(cp, i) | K static sequence in source order including implicit singleton, zero-based index, TT_INVALID past end |
| total_table_bytes | tt_total_table_bytes() | K u64 sum of all generated array lengths |

## Check the port

Run these Bash commands with the lane checkout, Python 3, Cargo,
rustc, Clang, llvm-ar, wasm-ld, Node and the pinned Laser and Lean tools.

```bash
source /Users/ccheever/k-port/lanes/text-tables/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/text/tables"
bash check.sh
bash check.sh bench
(cd "$LANE_ROOT/laser" && npm_config_cache="$LANE_ROOT/scratch/npm" npm_config_update_notifier=false npm --offline run check)
```

The first command after changing directory rebuilds and reruns the
proofs, differential tests, mutations and integration. It replaces
`evidence.json` with a completion marker only after all checks pass.
Keep `EXACT_UCD_DIR` unset for the offline run. To add the official
roundtrip, set it to the absolute directory containing the twelve
pinned Unicode 18.0.0 text files. The optional bench command prints
three paired samples of one ordered sweep consuming all properties
and every extension. It runs independently of the gate.

### Build and replay

* `oracle/record.sh` runs the pinned package offline using its original
  manifest, sources, tests and workspace release settings in an isolated
  Cargo workspace. `oracle/check.rs` first records the Rust answers in
  scratch. Each little-endian row stores the input, validity, all
  properties, extension count, each script in order and the first
  excluded index's sentinel. The header carries version and byte count.
  The recorder reads all unit character arguments and adds the integration
  seed, boundaries, 10,000 LCG draws (0x18c0ffee) and all code points.
* `python3 assemble.py` builds `$LANE_ROOT/scratch/tables.lsrk` from
  literal arrays, discriminants and version in the four generated
  files and the K sources in order (trie, lb, bidi, grapheme, script).
  Include the assembled source to share the constants. The production
  module needs no oracle, Cargo, runtime input file or Rust. The byte
  count covers exactly the arrays Rust counts, excluding the version
  and test-only alias spellings.
* `oracle/replay.py` encodes equal adjacent answers as ranges in six
  generated K files. `oracle/replay.lsrk` checks every input in each
  range with `laser test`. The 222 entries per arm include 216 row
  batches, one metadata comparison and five checks of private behavior,
  invalid inputs and the previously ported UCD test. Mutations of K
  scratch copies must compile and fail a test. The native ABI and
  Wasm replays also consume or check the uncompressed corpus. See
  `oracle/run.sh` and `oracle/evidence.py` for exact commands and counts.
* `oracle/ucd.sh` runs the original ignored Rust test and the K reader
  on both targets. `oracle/fixture.rs` serializes the unmodified Rust
  oracle as UCD-style ranges with synthetic aliases, representative
  categories and comments. This exercises the readers without an
  independent Unicode reference. `oracle/ucd.rs` and `oracle/ucd.mjs`
  lend raw file bytes and reusable scratch. K validates UTF-8, checks
  versions, parses aliases and ranges, applies defaults, compares
  every scalar and rejects each original seed. K checks one column
  per pass. Results below 0x110000 identify a mismatching scalar in
  that column. 0x110000 means success. Higher codes indicate a rejected
  input, count or seed. Callers discard scratch on failure.

### Integration and accounting

`oracle/adapter/run.sh` builds an isolated workspace under scratch.
The original five unit tests are copied verbatim, along with the
integration test file and the dependent `exact-text` engine and its
layout dependencies. The adapter crate contains the Rust enum
declarations, conversions from K results and a link to the K archive.
It omits the reference lookup bodies and tries. Rust requires a static
string and static extension slices. The adapter's build projects these
values from K, checks all scalars sharing a K key for identical ordered
answers, and emits immutable Rust storage. K chooses the key at runtime.
This extra storage belongs to the Rust adapter only.

Scaffolding counts use physical lines and exclude generated outputs.
The top-level files in `oracle/` total 848 lines including the benchmark,
the K replay and the evidence writer. The adapter adds 167 lines
(64 in the Rust facade, 10 K, 93 for projection and setup) plus a
149-line Cargo lockfile. The top-level check script adds 18 lines.
None count as ported Rust. See [coverage](coverage.csv),
[evidence](evidence.json) and [findings](research.md).
