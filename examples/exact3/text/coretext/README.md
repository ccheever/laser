# Core Text in Laser K

Experimental Apple backend for Exact3. [Coverage](coverage.csv) distinguishes
implemented operations from this interface plan. A name in the table alone
does not indicate a completed port. K symbols use the prefix `ct_`.

## Apple client

The [frozen exports](EXPORTS.md) supply the plan stack, sized font
directory, glyph measurements, line and run publication and draw handle
lookup. The [client](shared/tests/client.lsrk) imports only the two
published K files. Apple retains native objects and owns the frame.
The mixed shaper uses the shared pen, glyph and metric calculations.

## Current boundary

This is a mixed port. Keep the shipping Rust implementation. The [ledger](coverage.csv)
reports each source and test separately. See the [audit response](AUDIT-RESPONSE.md) for the independent findings and reruns. The [evidence](evidence.json) records
the stock and adapted Cargo failures, even when they are identical. The
case log in `oracle/cases.tsv` records distinct successful K calls on named
Rust test threads. Replaying a test through this overlay does not establish
that every operation it uses has moved to K.

The three differential rows cover face certification, OpenType tables
and the UTF-16 part of ffi.rs. Layered checks cover other modules, but their full host protocols
lack three-build differential traces. The seven replayed rows are checked
against the names of all their cases in the stock test log, including
ignored measurements. Integration is still blocked. See [research](research.md)
for the two Apple configurations and [the ledger](coverage.csv) for the
rows with no runtime port.

| Module | Running in K | Still in Rust or on the host |
|---|---|---|
| ffi and sys | `ct_fill`, `ct_byte`, `ct_unit`, `ct_cf_range`, `ct_c_string` | Apple declarations, CF and CT ownership, pointer lifetimes, narrowing each unit into CFString storage |
| certify and tables | AAT probes, table tags, acquisition, cancellation, publication, three parsers, cmap, proofs, cache queries and bounds updates | Retaining table handles, allocating initialized loans and extracting rectangles |
| fonts | Weight and style selection, names, custom stack search, resolved indices, replacement and invalidation, generic plans, metrics and generic face caches, interned language keys, stack members, bundled sources, coverage, resource lookup and system refresh requests | CTFont, CFDictionary and CFString slots, filesystem and framework calls |
| shaper | Request validity, cached matches, two-sided cut proofs, scalar templates and learned face maps, pens, monotone clusters, merged ranges, visual adjacency, retention limits, cascade training, CF token endpoint conversion and boundary ordering, session reset, option and tokenizer slots, cache routes, typed window history with byte and glyph arenas | Shaper lifetime, option and tokenizer handles, CF calls, run projection and glyph materialization |
| word cache | Bounded word index, safety upgrade, eviction, missing words, cascade dialogue, batch and assembly plans, harvest cursor, visual partition, packet allocation and replacement, rebasing and cut publication | Mutable directory loan, public run construction and CTRun calls |
| typesetter | Style admission, spans, spaces, breaks, tabs, fit, exclusions, hyphen requests, line box, source ranges, RTL offset, glyph positions, omitted intervals, hanging edges and interval ordering | Engine Flow construction and following-item classification, styles, paragraph lifetime, CF calls, cell projection and final Rust records |

The [session](session.lsrk) imports [numeric rows](state_rows.lsrk).
The check builds that module directly and also builds the whole implementation
with `--owner CtSession`. Rust keeps the generated session object. K owns
each sorted key directory, its word arena, and the fallback history. The
[adapter](oracle/adapter/bank.rs) marshals an entry or one selected run at a
time. Its temporary buffers do not hold records between requests.
The generated Rust binding for ordinary exports can take a typed slice
such as `CtSource`. Persistent methods take flat slices on this compiler.

Each OpenType table is limited to 4,294,967,295 bytes. The check builds
the supported Rust interface by running [table_abi.py](oracle/table_abi.py)
on the generated bindings. This passes native lengths to K before the
compiler converts slices to u32. A larger table produces a refusal for
analysis, publication and mask requests, or 65536 for a missing glyph.
An unmodified generated binding alone can still report OverflowTrap.
The [boundary check](oracle/wide.rs) exercises the native calls on 64-bit hosts.

A typical request is `ct_harvest`. The caller lends glyph rows and a zeroed
nine-word cursor. A result of 2 requests the bounding rectangle of the glyph
in slot 7. The caller records it through `ct_bounds_commit` and passes the
same cursor to `ct_resume`. A result of 3 selects a cache entry for publication.
The caller preserves already published entries on a later refusal. The K
directory's one-based ordinals address packets in the K owner. The host discards
the job on an ABI trap. The protocol assumes private, initialized, disjoint
loans and representable byte offsets.

The face driver retains four optional CFData slots. `ct_face_step` names
the tag to probe or acquire and consumes the previous reply. A missing
table differs from a present empty one. `ct_face_finish` checks capacity
before consuming the job. A short loan can be retried, a malformed
layout cannot be published. `ct_bound_step` asks for storage before a
rectangle read. The driver holds each CF reference through the last use.

Word slots contain a count, a glyph-lane length, five raw words per
glyph and interior cuts. `ct_emit` validates dimensions and cluster
overflow before writing. `ct_bundle` requests directory, file data,
font construction and name lookup. `ct_reset_step` and `ct_refresh`
select the cache or face index to reset. The remaining five partial
files and their [minimal binding examples](repro/) are described in
[research](research.md).

## Public interface and intended ownership

| Rust export | K counterpart and owner |
|---|---|
| lib reexports, ffi module | Static packaging. The host selects Apple targets and supplies opaque reference slots. |
| BundledFaceSpec {source, weight, weight_max, italic}, StackMember::{Family, Generic} | Catalogue source span, weight interval and slant, family span or generic ID. Catalogue owns copies. |
| Fonts::{new, default, named, lang, font} | Catalogue session, name lookup, language interning, face and size requests. Font IDs index retained faces, language zero means absent. |
| Fonts::{register_custom_stack, register_bundled_family} | Replace catalogue spans and invalidate resolved entries. Host loads bundle bytes on request. |
| Fonts::metrics | metrics projection. Catalogue caches by resolved face and size. |
| CoreTextShaper::{default, fonts, reset_session_caches} | Shaper session owns its catalogue, scratch, tokenizer and option handles, word, scalar, fallback and cascade caches. Reset invalidates environment-sensitive entries. |
| Shaper::{shape, metrics, fallback, word_boundaries, capabilities} | shape, metrics, fallback, boundaries and capability bits. Caller owns published runs and segmentation. K computes ordered byte clusters, pen positions and certifications over borrowed run data. |
| CoreTextTypesetter::{default, fonts, attributed_string}, Typesetter::paragraph | Typesetter shares a catalogue with paragraphs. wrap admits styles, text requests attribute ranges and returns a frozen string or named refusal. Paragraph owns flow, metrics, UTF indices and break cursor. |
| ParagraphLines::{next_line, rewind} | Line job owns width, indent, exclusion probe, retry limit and publication of the next start and block. Rewind preserves prepared text. |
| ffi::Utf16::{default, new, fill, byte, unit}, units, bytes | fill, byte, unit. Caller lends reusable unit and offset storage. K validates UTF-8, writes surrogate pairs and the terminal offset, returns published lengths. ASCII omits offsets. |
| ffi::Ref, Borrowed, Deref, handle methods own, borrow, as_ptr, object, Drop, CtFont::clone | Host retains and releases CF objects. Borrowed slots expire with the supplying object. No pointer crosses into K. |
| CfString::{new, of, units, text}, CfNumber::i8, CfArray, CfData::bytes, CfDictionary::{new, text_attributes} | Host string, number, array, data and attribute requests. The host holds each retained value. |
| CfLocale::new, CfTokenizer::{new, words}, words, core_foundation_version | Host tokenizer and version requests. The host copies the ranges before reset. K maps both signed UTF-16 endpoints to bytes, sorts them and removes duplicates with `ct_token_ranges`. |
| CfMutableAttributedString::{new, units, all, set_font, set_language, set_paragraph_style, freeze}, CfAttributedString::{new, units} | Host owns the mutable reference, transfers it once on freeze. |
| CtFont::{system, system_emphasized, named, from_bytes, main_bundle_resources_dir, sized, postscript_name, size, metrics, same, address, has_table, table, table_tags, bounding_rects} | Host font, identity, bundle, table and geometry operations. Face certificate owns derived glyph sets and overhang flags. |
| CtParagraphStyle::new, CtTypesetterObject, CtTypesetter::{options, with_options, new, units, line, suggest_line_break, suggest_cluster_break} | Host paragraph, typesetter and line requests. A returned line owns its run borrows. |
| CtLine::{from_attributed, width, trailing_whitespace_width, glyph_runs, runs}, CtRun::{range, rtl, width, glyphs, copy_into, font}, Run {font, range, rtl, width, glyphs, positions, advances, indices} | Host extracts vectors, K consumes geometry and UTF-16 indices while the line is live. |
| ffi::sys, reexports CFIndex, CFRange, CFTypeRef, CGGlyph, CGPoint, CGRect, CGSize | Platform declarations only, preserved verbatim. See the complete inventory below. |

## Platform declarations

All of these stay on the host under PORTING.md. The ABI and the framework
own their concrete layouts, global values and entry points.

* type — `CFIndex`, `CFTypeRef`, `CGFloat`, `CGGlyph`, `CTFontTableTag`, `CTFontTableOptions`, `CTFontOrientation`
* struct — `CFRange`, `CGPoint`, `CGSize`, `CGRect`, `CTParagraphStyleSetting`
* const — `kCFNumberSInt8Type`, `kCFStringEncodingUTF8`, `kCFStringTokenizerUnitLineBreak`, `kCTFontUIFontSystem`, `kCTFontUIFontEmphasizedSystem`, `kCTParagraphStyleSpecifierTabStops`, `kCTParagraphStyleSpecifierDefaultTabInterval`, `kCTParagraphStyleSpecifierBaseWritingDirection`, `kCTWritingDirectionLeftToRight`, `kCTWritingDirectionRightToLeft`, `kCTRunStatusRightToLeft`, `kCTFontOrientationDefault`, `kCTFontTableOptionNoOptions`
* static — `kCFBooleanTrue`, `kCFTypeDictionaryKeyCallBacks`, `kCFTypeDictionaryValueCallBacks`, `kCFTypeArrayCallBacks`, `kCFCoreFoundationVersionNumber`, `kCTFontAttributeName`, `kCTLanguageAttributeName`, `kCTParagraphStyleAttributeName`, `kCTTypesetterOptionAllowUnboundedLayout`, `kCTTypesetterOptionForcedEmbeddingLevel`
* fn — `CFRetain`, `CFRelease`, `CFEqual`, `CFStringCreateWithCharacters`, `CFStringGetLength`, `CFStringGetCString`, `CFArrayCreate`, `CFArrayGetCount`, `CFArrayGetValueAtIndex`, `CFDataGetLength`, `CFDataGetBytePtr`, `CFDataCreate`, `CFBundleGetMainBundle`, `CFBundleCopyResourcesDirectoryURL`, `CFURLGetFileSystemRepresentation`, `CFDictionaryCreate`, `CFDictionaryGetValue`, `CFNumberCreate`, `CFLocaleCreate`, `CFAttributedStringCreate`, `CFAttributedStringCreateMutable`, `CFAttributedStringGetLength`, `CFAttributedStringReplaceString`, `CFAttributedStringSetAttribute`, `CFStringTokenizerCreate`, `CFStringTokenizerSetString`, `CFStringTokenizerAdvanceToNextToken`, `CFStringTokenizerGetCurrentTokenRange`, `CTFontCreateUIFontForLanguage`, `CTFontCreateWithName`, `CTFontCreateWithFontDescriptor`, `CTFontManagerCreateFontDescriptorFromData`, `CTFontCreateCopyWithAttributes`, `CTFontCopyPostScriptName`, `CTFontGetSize`, `CTFontGetAscent`, `CTFontGetDescent`, `CTFontGetLeading`, `CTFontGetXHeight`, `CTFontHasTable`, `CTFontCopyAvailableTables`, `CTFontCopyTable`, `CTFontGetBoundingRectsForGlyphs`, `CTParagraphStyleCreate`, `CTTypesetterCreateWithAttributedStringAndOptions`, `CTTypesetterCreateLineWithOffset`, `CTTypesetterSuggestLineBreakWithOffset`, `CTTypesetterSuggestClusterBreakWithOffset`, `CTLineCreateWithAttributedString`, `CTLineGetGlyphRuns`, `CTLineGetTypographicBounds`, `CTLineGetTrailingWhitespaceWidth`, `CTRunGetGlyphCount`, `CTRunGetAttributes`, `CTRunGetStringRange`, `CTRunGetStatus`, `CTRunGetTypographicBounds`, `CTRunGetGlyphs`, `CTRunGetPositions`, `CTRunGetAdvances`, `CTRunGetStringIndices`

## Build and measurement

Use Bash, Python 3, Node and the pinned `LASER` and `LASER_LEAN_CHECK`.
Source the port environment for the tool paths, `LASER_PIN` and `EXACT3_PIN`.
Point `RUST_TREE` at the pinned Exact3 checkout for live comparisons.
The Apple integration also needs the offline Rust toolchain with the
macOS SDK and wasm32-unknown-unknown target. Keep `LASER_CACHE_DIR`,
`CARGO_TARGET_DIR` and `CT_SCRATCH` outside the checkout. Relative paths
resolve from the invoking directory.

* `./check.sh k-only` runs the committed vectors and compiled negative
  controls without a Rust tree. It writes no integration verdict.
* `./check.sh portable` exercises the non-Apple path on either host.
  With a Rust tree it additionally compares the unedited raw OpenType
  parsers. Without one it explicitly reports no live comparison. Both
  cases write incomplete evidence with `passed=false` and exit 2.
* `./check.sh diff` regenerates the vectors on macOS and compares them
  byte for byte. It stops before integration.
* `./check.sh` on macOS with a Rust tree also runs mixed and unmodified
  suites, ignored release tests, product link maps, face transactions,
  custom stack comparisons, dynamic Apple builds, plan-specific Tier-2
  window tests and a separate early return for every adapter entry.
  A failed gate exits nonzero. Off Apple or without Rust, the default
  check follows the portable path.
* `./check.sh bench` times UTF-16 refill in the same process as the optimized
  Rust oracle. It alternates order after a warmup. See [samples](oracle/bench-update7.txt)
  and the [measurement limits](research.md).
* `python3 oracle/audit_faults.py` checks the unchanged source, then
  requires each of the 21 edits from both reviews to fail an ordinary vector test.
* `kmutate tables.lsrk --root . --run 'bash oracle/sample.sh' --jobs 1`
  tests an isolated copy of the entire K implementation against the
  ordinary tests, Rust-recorded vectors and a separate high-slot overflow probe. The [pin manifest](oracle/mutation/pins.tsv)
  distinguishes retained and refreshed results. This sample needs a C compiler.

The default scratch directory is `$CARGO_TARGET_DIR/coretext-k`. The optional
`CT_SCRATCH` selects a separate overlay. Commands that share one overlay run
sequentially. The check writes `evidence.json` and the Apple `cases.tsv`
in the run directory. The tracked reports are reviewed snapshots copied
explicitly from that directory. No test source is patched. The recorder copies the private
Rust modules into scratch to observe otherwise inaccessible operations.
The adapter installer restores the source from the pin, replaces method
bodies and includes the generated Rust bindings in that separate tree.
The product check wraps the nested Cargo executable to keep the unmodified
link tests offline and locked. The Rust library is Apple-only. The portable
K suite and the Rust product test for excluding Core Text on Wasm answer
different questions.

The [float edge suite](oracle/floats.rs) and the recorded pen and catalogue
checks compare computed NaNs by class and other values by bits, including
the sign of zero. Packet storage round trips opaque
payloads without doing floating arithmetic. The native Rust checks link
with matching ThinLTO using Cargo's reported artifact paths. No check
searches for a profile-specific dependency directory.

## Scaffolding

Excluded from implementation totals are 1,682 lines under `oracle/adapter`,
3,801 lines of harness and test code directly under `oracle`, and 69 lines
in `check.sh`. Generated bindings and binary fixtures are separate.
