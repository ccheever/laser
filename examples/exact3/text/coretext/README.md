# Core Text in Laser K

Experimental Apple backend for Exact3. [Coverage](coverage.csv) distinguishes
implemented operations from this interface plan. A name in the table alone
does not indicate a completed port. K symbols use the prefix `ct_`.

## Interface and ownership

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
| CfLocale::new, CfTokenizer::{new, words}, words, core_foundation_version | Host tokenizer and version requests. Token ranges borrow the current string until reset. |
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

## Measurement plan

Use repeated UTF-16 refill on the same mixed-script corpus, comparing both
published arrays and both index mappings. Warm both paths and alternate
optimized Rust and K in the same process. Report raw elapsed nanoseconds
and live buffer capacities. The workload includes the K call boundary.
It does not establish shipping performance for line layout.

## Running

Set RUST_TREE to the pinned Exact3 checkout and source the compiler
environment. Run `./check.sh` on macOS, `./check.sh k-only` without Rust,
or `./check.sh bench` for the UTF-16 comparison. The fixture design and
limits are in [research.md](research.md). The crate itself is Apple-only.

The checked-in table harness copies the private parser modules unchanged
into scratch for observation. The adapter replaces both modules in a
separate tree and forwards through the generated bindings. Raw CF handles
and returned arrays are Rust values. The K face job orders seven table
requests and stops at the first opaque Apple table. On a refused parse
no state is published. The Rust driver owns the borrowed storage and
releases CF objects on return.
