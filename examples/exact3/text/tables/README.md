# Unicode tables for Exact3

Experimental K counterpart of `exact-text-tables` at Exact3
`fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`. Shipping Rust stays in place.

## Interface and ownership

All six files (2,782 source lines and 328 test lines) are complete
at rung 3. The original budget and hourly roundtrip tests passed
with official Unicode 18.0.0 data. Both the pinned Rust tables and
the K library agreed with all 13 tested properties on every scalar.

The four committed K modules `gen_lb`, `gen_bidi`, `gen_grapheme` and
`gen_script` own the immutable data, shapes, enum constants, byte counts
and accessors for the module lifetime. K owns bit extraction, both trie
layouts, tag selection, checked signed glyph mappings and extension
ranges. The production library allocates nothing. Callers own the
arguments and returned values and discard results on ABI failure.
Rust supplies the oracle and integration scaffolding.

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
| script_extensions | tt_script_extensions_start(cp), tt_script_extensions_len(cp), tt_script_extension(cp, i) | K static sequence in source order including implicit singleton, zero-based index, TT_INVALID past end |
| total_table_bytes | tt_total_table_bytes() | K u64 sum of all generated array lengths |

## Check the port

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and
`CARGO_TARGET_DIR` to the compiler, checker and writable output paths.
Run from this directory or invoke the script by path. Each run prints
its new work directory under the target directory.

```bash
bash check.sh library
bash check.sh
bash check.sh bench
```

* `library` concatenates only committed K with Bash and cat, verifies
  with Lean and builds native64 and wasm32. It needs no Rust checkout,
  Cargo, Python, Unicode inputs or test fixtures.
* The full check and benchmark also take `RUST_TREE`, the root of the
  pinned Exact3 tree. Use Python 3.9+, Cargo with cached dependencies,
  rustc, Clang, llvm-ar, wasm-ld and Node. Set `COMPILER_PIN` to record
  the compiler revision outside the coordinated build. The fallback
  records the executable digest. The check requires the Exact3 pin
  above and accepts it as `EXACT3_PIN`. Only a successful full run
  writes passing [evidence](evidence.json).
* To reproduce the committed evidence, set `EXACT_UCD_DIR` to a flat
  directory of the twelve files in [ucd18.sha256](oracle/ucd18.sha256).
  The gate verifies them with `shasum` and records the digests.
  The [Unicode 18.0.0 UCD](https://www.unicode.org/Public/18.0.0/ucd/)
  has DerivedBidiClass and DerivedGeneralCategory under `extracted/`,
  GraphemeBreakProperty under `auxiliary/`, emoji-data under `emoji/`
  and the other eight at its root. Keep inputs outside the repository.
  An offline run without this variable reports the skipped official
  checks and writes an empty digest map.
* `bench` prints three paired samples of an ordered sweep consuming
  all properties and extensions with a Rust control.

### Data provenance and updates

The committed K started with a one-time transcription of the pinned
generated literals and shape descriptors. The 46,591-byte accounting
matches the original arrays. It excludes the version and test-only
`gen_names.lsrk`. The upstream Python tool `text/tables/gen_tables.py`
falls outside the six assigned Rust files. The local [generator](gen_tables.py)
adapts its UCD decoder and compression search to emit K. It supports
dense and run leaves, including 8- and 16-position run blocks.
For a maintenance update run `python3 gen_tables.py "$EXACT_UCD_DIR" output`
with the intended data version. Review the five files, ABI tags,
version checks, budget, and sentinels before replacing the committed
modules. The library build never invokes this generator.

### What the gate checks

* The isolated Cargo workspace uses the original crate manifest, tests,
  sources and release settings. The recorder captures all 59 character
  arguments, one integration seed, 31 boundaries, 10,000 deterministic
  draws and the full code point range. Rows include validity, properties,
  ordered scripts and the excluded index. The header carries version
  and byte count.
* Six K test parts expand all 1,124,203 rows. Each arm runs 216 vector
  batches, one metadata case and nine checks of private behavior,
  invalid inputs and the reader. The gate rejects 45 K mutations by
  test failure. It also checks the native and Wasm ABIs, native index
  sweeps and eight corrupted glyph entries on both targets. Three
  additional mutations weaken the glyph contract. Each must expose
  the expected invalid result on both targets.
* The reader uses the unchanged UTF-8 validator from base snapshot 002
  in `vendor/base/text.lsrk`. K validates headers, parses aliases,
  paints defaults and explicit ranges, compares each scalar and checks
  the 13 seeded mismatches. The caller lends file bytes and a reusable
  column. A result below 0x110000 identifies a differing code point,
  0x110000 means success and higher codes reject input or invariants.
  The reader has room for 1,024 aliases per property. A failed call
  leaves the column unusable.
* `oracle/fixture.rs` serializes the Rust lookup results. The original
  ignored test and both K readers run on those files, plus 31 variants.
  The official run checks the original sources independently.
  `oracle/regenerate.py` also regenerates all five K files byte for byte
  from both sets of inputs. Only the synthetic set needs extra enum
  order and surrogate rows.

### Mutation survey

The [survey](oracle/kmutate.tsv) is separate from the gate. With the
official inputs set, run the following from this directory with
`kmutate` on PATH. Each copy uses its own joined K source. The 91
pinned fixture rows and metadata in `oracle/vectors.lsrk` are checked
against the Rust recording during the full gate.

```bash
for file in bidi grapheme lb script trie ucd; do
    kmutate "$file.lsrk" --root . --jobs 3 --run 'bash oracle/kmutate.sh' \
        --out "$TMPDIR/$file.tsv"
done
```

### Integration and accounting

The isolated adapter workspace retains all five original unit tests,
the integration file and the dependent `exact-text` engine and layout
dependencies. Rust converts K results to the original types. For
`&'static [Script]`, it stores typed copies of just the two constant
arrays of tags. K supplies the start, length and every element at
runtime. Rust verifies each tag before returning the borrowed slice.
Three relinks against defective K exercise this path.

Scaffolding counts are physical lines. Top-level files in `oracle/`
total 1,513 lines including the 210-line survey and benchmarks. The adapter adds
164 lines (70 Rust and 94 setup and test lines) and a 149-line lockfile.
`check.sh` adds 39 lines and the maintenance generator adds 427.
No scaffolding or shared base code contributes to the Rust totals.
See [coverage](coverage.csv), [audit response](AUDIT-RESPONSE.md)
and [research](research.md).
