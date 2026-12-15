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
The host discards any result on ABI failure. Rust is only a test oracle.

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
| bidi_bracket | tt_bidi_bracket(cp) | K (partner << 2) or kind, zero for None |
| bidi_mirroring_glyph | tt_bidi_mirroring_glyph(cp) | K scalar, zero for None (no U+0000 target at this pin) |
| grapheme_break_class | tt_grapheme_break_class(cp) | K grapheme tag |
| script | tt_script(cp) | K script tag |
| script_extensions | tt_script_extensions_len(cp), tt_script_extension(cp, i) | K static sequence in source order including implicit singleton, zero-based index, TT_INVALID past end |
| total_table_bytes | tt_total_table_bytes() | K u64 sum of all generated array lengths |

## Evidence plan

Compare every result, extension order and count on every Unicode scalar,
plus boundary and seeded inputs. Run the crate cases with Laser tests,
check both targets with Lean, and keep out-of-band K mutations.
Test scaffolding lives in `oracle/` and contributes no runtime behavior.

For the native baseline time one ordered traversal of every scalar,
consuming all properties and every extension in the same checksum. Use
optimized builds, warm up, alternate order, retain raw pairs and compare
median pairwise changes and spread. Repeat Rust as a noise control.
Measure peak resident bytes in separate processes and record static
table bytes. This measures the crate in isolation.

## Run in the lane

```bash
source /Users/ccheever/k-port/lanes/text-tables/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/text/tables"
bash oracle/run.sh
TMPDIR="$LANE_ROOT/scratch" python3 oracle/mutate.py
```

`oracle/reference.sh` creates an isolated Cargo workspace under scratch,
with symlinks to the unchanged package manifest, library and tests. It
uses the pinned workspace package settings and release profile.
`oracle/check.rs` tests the generated native bindings and writes the Rust
answers read by `oracle/wasm.mjs`. All outputs go under scratch.
