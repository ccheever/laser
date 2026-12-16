# Terminal study

The first workload cycles through every u8 sextant mask 4096 times. Compare wall clock nanoseconds for optimized Rust plus its certified C11 mapping against a K ABI call. Alternate order across eleven pairs after warmup and run a second Rust sample as a noise control. Check all sums. Both kernels take scalars, return one scalar and have no heap allocation. Keep shipping Rust. This is a boundary measurement only.

The first differential replays all 256 masks including every high-bit alias, in sixteen batches. Changing the mask from 63 to 62 failed the replay. Lean retained two arithmetic checks. The experiment replaces the mapping only and leaves pixel sampling in C11.

## Runtime and evidence boundaries

The stock tests run before any adapter edits. The Rust example imports private bodies from the disposable reference tree for operations including editing, alignment, scroll position, OSC, image admission, scalar sanitation, raster fitting and SGR. A replay compares outputs, including order and public errors. It cannot by itself prove that the product is using K. The separate integrated run traces successful ABI returns in the original test threads. For each observed function a negative control supplies a default return instead. The check records whether the original assertion fails or the independent call requirement detects the missing return. A trace alone establishes execution and offers weaker evidence than a failed Rust assertion. For every trace-only detection, the supplemental answers test must fail an assertion on the same bypass. Its output is recorded separately. The two deliberately faulty PNG readers and the independent nonterminal linking check are outside this call set.

The generated differential uses deterministic mixed grammars and values for 48 groups. Each gets at least one million comparisons. The Unicode loops cover 1,112,064 scalars for grapheme context and 1,114,114 candidate values for scalar sanitation. The generator checks the 1 MiB paste boundary and link insertion versus reuse at the u16 limit separately. An overflow panic on reuse is caught in the reference and compared to the K error word. The adapter converts this result back to a panic. The native generator compares float results by bits. For each f32 argument it places both signed zeros, both infinities, a quiet NaN and both signs of the smallest subnormal in otherwise finite examples. It checks scroll returns, rectangles, border insets, column counts and definite offers against the pinned Rust expressions. The older serialized K replay compares NaNs by class because K bit conversions canonicalize them. Full counts and commands are in evidence.json.

## Dependencies and ownership

The unchanged files in vendor/base come from snapshot 007. They supply scalar decoding, classification, table lookup, decimal and Base64 operations. The unchanged Unicode 18 tables in vendor/text/tables come from the text port. The width data in vendor/width/data.lsrk comes from the exact unicode-width 0.2.3 state machine used by the reference. The Rust table generator enumerates transition results and emits compressed classes and 132 states. The gate compares a regenerated table byte for byte. K performs the reverse scan and the extended grapheme rules at run time.

No upstream record type was forked. Local counterparts for the unavailable terminal-specific dependencies include the streaming VTE decoder in keys.lsrk, the grapheme and width machines in measure.lsrk, and the tagged settlement, VM, terminal guard and frame-slot protocols in host.lsrk, ibex.lsrk, unix.lsrk and surface.lsrk. These protocols still rely on the Rust engine, VM, platform or store for effects. Surface slots are lent under a lock. The adapter projects identities, stores Arc payloads and applies host effects. The grid retains Rust cells and lends a serialized plane plus continuation marks. K stores links in a byte buffer with cumulative ends. The PNG decoder, VT emulator, persistent scene and session owners, C11 rasterizer and external callbacks remain Rust or host work. Those limits preclude claiming the whole crate.

## Ownership pass on 335a4d45

Before editing, the full gate at 430c11ea14 reproduced the existing 3,983 vectors, 87 replay tests, 38 generated groups and 63 fault refusals. The next pass began with the largest incomplete source file, paint.rs. Replacing the field vectors with an arena let the same K layout drive viewport painting and vertical caret navigation. Rust still applies drawing requests to Grid. The packed-cell blitter now decodes flags, colors and scalar widths before requesting those writes.

TermKey is a single imported record for image, reload and surface. The native build imports the sibling file. After the update to 3214567e the full native and Wasm replay also imports the sibling. The focused mutation harness still selects declarations and functions for each isolated program. The publication table uses editable TermShown slices and open addressing. A focused native probe checks collisions and insufficient space because 335a4d45 could not lend an editable slice of a local record array. A minimal probe now passes on 3214567e. The native check remains useful for the actual Rust ABI. The other persistent data uses caller buffers. K handles the grid link table, printed history, VT byte offsets, slot transitions, image eviction ordering and fixture payload copying. Rust still retains public and shared values as listed in coverage.csv.

The additional generated groups compare viewport, motion, publication, cache and cell blit results, then exercise all five operations with floating inputs. The latter use exact Rust bodies with the fields those bodies read and no engine dependency. A separate Ibex example compiles an echo and a throwing function, probes a missing export and replaces the module periodically. Fixed replay uses the successful or failed call and fault counters. The full carrier comparison also checks the returned value or complete debug error. Retired-engine reconstruction and malformed plan replies remain direct state tests. The original Cargo tests do not call the VM, so this evidence supports only differential coverage there.

The supplementary mutation campaign kept the 160 audit rows for color, keys, measure and pointer under 91ed8193. It added 520 rows from 13 changed modules or vector sets on 335a4d45. The shared declaration and lib constants have zero candidates. Of the new 520, 466 were refused immediately and 54 survived. Expanded tests refused 52 of 69 rechecked columns, including both remaining negative-height clipping substitutions. Combining both pins gives 614 initial refusals, 62 survivors and four historical timeouts. Recheck refused 62 of 83 positions. The other 21 have explanations in mutation-survivors.tsv. The width arithmetic proof is listed separately. The sample describes these substitutions only.

## Misses and regressions

* A VT notice could fit the decimal count and run out of space for the suffix. Checked copying now refuses the short buffer before publishing an offset. A reload fallback test gave the same bytes to the authored and test IDs. A second case removes the authored ID and catches a column mix-up.
* Two raster substitutions still skipped a height check. With the visible origin at i32::MIN and negative height the reference returns before computing the lower edge. The regression now refuses all four substitutions on that line.


* The [independent audit](AUDIT-RESPONSE.md) exposed missing decoder and layer boundaries. A maximum-column rectangle trapped in K where optimized Rust returned false. Intersection had a related trap. The two-profile method probe now retains answering and checked results as vectors.
* A dynamic byte comparison trapped on a short suffix. The explicit bounds check in term_match applies to all nonliteral needles in the port.



* The zero-column diff originally printed an unwanted clear-screen sequence. A zero-length previous grid and a missing grid have different meanings. A separate presence bit fixed both failing comparisons.
* A cached Cargo adapter build script survived a reference restore because the original timestamps were older. Touching the restored build.rs as well as lib.rs ensures a fresh reference harvest. The failure was a missing TERM_LIB in the unmodified branch.
* A running mutation check detected that grid.lsrk had changed since concatenation and stopped with `AssertionError: grid`. The evidence was regenerated from a consistent revision.
* The inverted soft-break guard in the first wrapping sample stalled on an empty string. Two mutant child processes were stopped by PID. A failing soft-break case now runs first. The rerun refused that change without a timeout. Signed zero, an invalid VM status, a zero-sized view, invalid offsets and capacities, a decreasing scrollback counter, invalid fitting dimensions, an invalid renderer mode and Control-key canonicalization all gained checks after sampling.
* The first 21-frame screen replay failed `FAIL test_term_screen` on all three builds. The presence fix passed all 21. Invalid UTF-8 followed by an ASCII byte, raw C1 controls, OSC cancellation, DCS termination and CSI ignore transitions were checked against an additional 11 Rust decoder steps.

* A field replay initially failed on CRLF. Paragraph layout treats it differently from field editing. The K caller now selects the matching grapheme mode at each boundary.
* Converting an entire packed link word to u16 failed two original grid tests with TryFromIntError(PosOverflow). Conversion now applies to the payload after removing the append request. A similar error in the generator involved the tab projection bit in a glyph. Both paths have separate flag and width checks.
* A semantic fault changing the fallback scalar width threshold escaped the fixed replay. U+00E9 now exercises the ordinary one-column path alongside U+25FD and U+25FE on the special path. The full scalar comparison uses the original sanitizer.
* The sampled grid early-break and two VT cursor mutations stalled. The renderer and the UTF-8 scan now check forward progress. Reapplying all three changes causes failed tests. The image sample bound now has a shared helper so equal f32 endpoints can be exercised without allocating a huge pixel plane.

## Historical independent audit sample

The fresh campaign ran kmutate on all 18 implementation files during the compiler rollout. The 17 modules with candidates each supplied 40 substitutions. The constants file supplied zero. A first attempt for image timed out on the unchanged copy and seeded nothing. A complete retry succeeded. Color was resampled after moving its dynamic comparisons. Only the fresh color sample is included. The separate main gate uses one compiler pin throughout.

The 680 raw rows in oracle/audit-sample.tsv preserve the sampled positions. There were 630 initial refusals, 38 survivors and 12 timeouts. Rechecking the last two categories at every matching column produced 58 distinct checks, with 30 refusals and 28 equivalent substitutions. See oracle/audit-rechecks.tsv. The 32 explanation rows in oracle/pre-ownership-survivors.tsv cover both campaigns and m9. One row covers the same boundary substitution at three columns in raster.lsrk. The sample mixes pre-fix and post-fix code. The added field progress check shifts the original paint.lsrk lines 59 through 82 down one. Both rechecks and the main gate exercise the final code in the affected functions.

New cases distinguish an empty previous grid plane from a complete descriptor, malformed text from valid UTF-8, a blank from an underlined, reversed or background-painted space, zero overlap from a one-cell copy, and a continuation at column zero from one with a predecessor. A disabled cache subtraction guard, two image admission changes, a checked hyperlink search, three decoder changes and these grid mutations now fail tests.

## Earlier fault sample

All 18 implementation files had a passing unchanged copy. The 17 executable modules had 40 sampled changes apiece. The constants-only lib.lsrk had zero candidates and has a separate semantic fault in the main gate. Of 680 initial substitutions, 573 were refused, 104 survived and three timed out. The raw results are in oracle/mutation-results.tsv. This file preserves original line numbers before the progress guards and the shared sample bound were added.

The supplementary replay uses each reported line and operator. Because kmutate omits token columns, it repeats ambiguous substitutions at every matching occurrence. The 107 surviving or timed-out rows thus yield 123 distinct checks after de-duplication. The final tests refused 99 and accepted 24 equivalent substitutions. See oracle/rechecks.tsv for positions and oracle/pre-ownership-survivors.tsv for reasons, including equivalent substitutions found before this sample. The sample cannot establish exhaustive fault coverage.

## Timing and memory


The original timing baseline predates this audit revision. For 1,048,576 sextant lookups per sample the median over 11 pairs was 6,660,384 ns for Rust and 6,507,847 ns for K. The second Rust median was 6,642,821 ns. Each checksum was 128,092,700,672. Separate Linux processes reported peak resident sizes of 2,576 KiB and 2,636 KiB respectively. This includes the executable, runtime and process overhead. The sample cannot distinguish a speed difference reliably on this shared host. The result does not estimate memory or throughput for a real session.
