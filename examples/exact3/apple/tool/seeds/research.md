# Apple Swift fault seeds

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Language, Compiler, Interop  
**Author:** Codex  
**Date:** 2026-12-15

## Registry and patches

[observed] The pinned JSON is compile-time data. The committed little-endian
registry is compared against Rust's deserialized rows. The generic scanner
also accepts caller-edited snapshots. Each offset names a length-prefixed
UTF-8 string or counted list. A validated snapshot permits a forward cursor
and in-place overlap-safe edits. See [the interface](README.md) and
[the oracle](oracle/harvest.rs). Snapshot 006 supplies Unicode and byte
ordering. Local code implements ordered distinct file selection, Debug
quoting, non-overlapping match counting and replacement. The escape
boundaries come from the pinned Rust toolchain.

[observed] The first complete replay passed 346 checks on three arms.
The first timing driver used a relative native search directory and failed
with "ld: library 'seeds' not found". Using the scratch archive's absolute
directory at execution fixed linking. [Pairs and memory](bench.json)
include owned strings, allocation and byte equality. A prepared Rust
registry wins on Head.swift. The free Rust function parses JSON on every
call. Its loss is weak evidence for the matcher. The standalone optimized
module uses a String error carrier on this successful path. RSS includes
both arms and the harness. This does not establish integrated parity.

[inferred] The table walk and defensive frame comparison are plausible
costs. Profile the integrated build separately before replacing the
linear walk with a generated file index. A reusable index is a library
experiment. No language change proposed. The operation names and checked
windows suffice. Pilot and sanitizer execution matter because ordinary
return after a partial scratch edit does not imply publication.

The lane excludes reviewers. Astra 6.3, Fable and Neon seats remain open.

## Staging and the integrated build

[observed] [Staging](stage.lsrk) keeps order, remaining paths,
the offsets of both streams and the first failed I/O across calls.
The caller retains three disjoint buffers and one open file for an
outstanding request. The host performs an individual operation and
releases the handle on K's close request. Staging preserves an earlier
successful path if a later read or anchor fails. It does not make fs::write
atomic. A cancelled write may already have changed a file. The host
discards the candidate and never retries a committed write. Whole-file
reads split at 32 KiB growth boundaries. The public word layout is fixed
width as in LLP 0041.004. A frame beyond the portable u32 range cannot
be represented. The regular tests do not allocate a 4 GiB string.

[observed] The original and adapted modules produced identical results,
path lists and staged bytes in [17 cases](oracle/stage.rs). This includes
missing files, invalid text, a bad output parent, a directory instead of
a file, duplicate paths, unchanged sources, unknown selection and a
later refusal after publication. The state tests inject stale replies,
interruption, cancellation, short reads and writes, mkdir errors and
write-zero failures. Rust has no public cancellation or resume interface.
These extra checks cover K's protocol. They cannot establish Rust
cancellation parity.

[observed] K's job API takes more code than Rust's synchronous fs calls.
Numbered cells preserve the lead's ABI but make mistakes easier. A
private view of AtJob and AtRequest would improve field access. An
overlapping copy and the named whole-slice loans already work in K.
No proposed language change. Keep the current checked functions and
try a table index and different scratch growth in a separate profile.

[observed] The release comparison covers the file and scratch boundary
as well as the section. See [the paired measurements](bench.json).
The directory and filesystem cache are warm after two rounds. Each
sample has two identical Rust arms as a noise control. Intervals are
percentiles of 4,000 resamples of eleven paired ratios with seed 42.
The integrated interval crosses one and the control varies considerably.
Process peak memory is a joint cost. It cannot isolate either allocator.
The adapter holds clean and patched bytes simultaneously and copies the
registry back into Rust values for public field access. The integrated
benchmark calls the staging entry directly, without this latter conversion.
Do not adopt. The lane has no rendering or signing benchmark.

## Oracle boundary

[observed] The wave tests use Rust's own literal string edits. They never
call the production registry. The compiler proxy extracts those literals
and checks candidate edits against the Swift input observed at swiftc.
For a repeated anchor it includes nearby context to name one occurrence.
The K method replays ordered rows on the original bytes and the proxy
must obtain identical output before compiling. An unchanged source or
assembled probe uses an empty patch list. This tests copying, selection
and exact Swift bytes. Rust still builds fixtures, chooses assertions
and checks UIKit through the actual simulator. The replay does not
implement UIKit in K. The portable recordings do not require Xcode.

[observed] A separate crate-linked oracle records the 29 affected files
and all 240 retired names' target files. It includes malformed and edited
registries in supplementary tests. The generated population is skewed
toward refusals. Its byte cases also compare UTF-8 acceptance. Separate
bypass faults replace each generated binding's answer with zero or false.
The check must observe a failed assertion. The sampled mutation sweep is
bounded and cannot certify all possible edits. The first sweep missed
a wrong parent name of the correct length and lost anchor-error status.
Both now have direct tests. The two redundant rejection paths are in
[the survivor table](mutation-survivors.tsv).

[observed] Two independent runs of the integrated comparison moved
the paired median from 1.16 to 0.93 times Rust. Both bootstrap intervals
cross one. The first samples are in bench.json at dc0e9431b. The second
run measured 3.28 times prepared Rust for the pure matcher. This is a
regression. The comparison against Rust loading the registry each time
favors K, and does not justify replacing a reused registry. The two
versions of this experiment used the same production K.

[observed] The live wave suites passed 9 and 7 cases without simulator
skips. The compiler proxy observed 58 and 152 Swift files, with 14 and
36 edited hunks respectively. [The recording](oracle/swift.json.xz)
preserves 89 distinct input and output pairs, including already
assembled probe inputs. All 89 passed the native three-arm and Wasm
replays. The portable recording covers the inputs the host actually
selected. Runtime-conditional branches for different SDKs could select
other inputs.

[observed] On the lead's combined graph, 205 source files built into one
archive with 7,421 Lean approvals and 4,462 residual checks. Run the
lead's combined.build on the groups returned by combined.manifest that
have source files. This result describes the integration checkout at
dc0e9431b. The standalone group uses the same immutable types.lsrk.

## Integration limit

[observed] The first unfiltered Apple library run reported 423 passes,
43 ignored and two failures. The archive lacked a Git directory.
Initializing Git in the disposable copy let the unchanged stamp test
enumerate apple/images and pass. The checker now does this before
running the suite. The remaining failure is independent of the seed
implementation. The original Rust and K-linked executables both failed
the same ratchet at 23,066 lines of Swift against a ceiling of 23,000.
The gate remains in place. No line in the Swift sources or their budget
belongs to this group. Keep the four coverage rows at rung 2.

[observed] The K port shares AtSpan through a sibling import and uses
the lead's AtSeedRegistry, AtSeedPatch and AtSeedSelection field
declarations. The scratch join gives private helpers access to each
other. No Exact3 dependency needed a local replacement. The template
data and escaped scalar ranges are K literals. A change to the pinned
table or the Rust Unicode tables needs a new comparison.

## Update 6 ownership check

[observed] The integration branch still held the hook-only version.
Before making changes I ran the unchanged checker at 5d5ea4350's
parent with compiler 335a4d45. The evidence committed at 5d5ea4350
includes both simulator binaries, the original Swift ratchet and a
second library failure in the launch fixture. The held case returned
the generic phone refusal instead of the app-did-not-end message.
Both unmodified and adapted executables passed the isolated launch
test with their original timeout. The prebuilt stamp test passed in
the full run after scratch Git initialization.

[observed] The registry already lives in the K table. The adapter
converts editable Rust fields to the ABI and converts the K offsets
back to borrowed field references. It now checks strict order before
each BTreeSet insertion and has no intermediate vector of file names.
The staging adapter used to own the two stream failure messages, the
invalid-frame message and the fallback formatting of three protocol
errors. The K function at_seed_failure_text now emits all six. An
undersized destination stays unmodified. No new language feature was
needed. Shared imports already supply all four layout types and
the stage function drives all transitions between host calls.

[observed] The new build added eleven Lean approvals and no residual
checks. The combined graph now has 7,432 approvals of 11,894 sites.
The three native arms and Wasm each passed the additional diagnostic
test, including exact capacity, one byte short and codes with no
message. Calling K for the length and again for the text adds two calls
and an output allocation on these failure paths. The timed workloads
succeed, so they do not measure those calls. There are no floating
point arguments. The shared source and vectors still use portable u32
lengths. A larger frame remains outside the ABI.

[observed] The new stage text changed the five sampled kmutate sites.
All five initially survived. The tests now distinguish a final parent
component from three dots, a request for 2^32 bytes from one byte less,
a parent path ending in repeated separators, excessive or inconsistent
read completions and a shortened loan on close. See the [same faults
before and after](oracle/stage-mutations.tsv) and the [guard
tests](oracle/state.lsrk). All five were rejected on rerun. This tests
the buffer request arithmetic without allocating a four-gigabyte array.
The other four production files retained their sweeps from 5d5ea4350
after checking source bytes, reference inputs and compiler pin.

[observed] The final unfiltered Apple tool library run passed 424 tests
with 43 ignored. Only the same Swift ceiling failed. All 13 active
exact-macos library cases and 16 wave cases passed. The 210 live Swift
observations matched the committed recording in full. The final
benchmark took 3.32 times the prepared Rust time (95% interval
3.29–3.40), 0.056 times the free Rust time (0.047–0.059) and 0.59
times Rust on staging (0.26–2.79). The staging Rust control interval
was also wide at 0.46–2.26. Shared process RSS peaked at 4,341,760
bytes. Retain shipping Rust. The prior raw sample is in bench.json at
5d5ea4350. No proposed language change or new compiler blocker.
