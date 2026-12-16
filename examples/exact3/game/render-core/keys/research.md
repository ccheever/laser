# Shader key ownership

## Inherited experiment at 03cc742837

This section preserves the lead’s initial findings. Later sections report
the current implementation. The historical measurements and mutation
receipts can be read at that revision.

The wire format sorts names as UTF-8 and selection words as u32. The
pair 1 and 256 catches a bytewise word comparison. Each row's fixed
overhead is 48 bytes. Successful decode returns the first remaining
byte. The host materializes the public BTreeMap only after the K
prefix check, so an invalid row cannot publish a partial map. Rust still
owns the map, lookup and the builder's conflicting provenance logic.

The 337 vectors include 189 byte-range token checks against the original
Rust lexer and 44 namespace outcomes with and without the deliberate
scope error. The first release-mode oracle could not call assemble_seeded
(E0599). The differential now builds Rust under the pinned dev profile.
The timing still uses release. A for loop ending at slots*4 failed the
Lean cutpoint check. A typed local for the same bound fixed both packing
and reading. The Wasm check also caught a replay loop with a dynamic
end expression after all three native arms agreed.

The K assembler borrows the text and output and retains no heap state.
The input-independent prelude occupies 4,720 bytes. Scope rewriting
uses an eight-byte span and one flag per token, plus output storage.
The two passes copy only into a buffer large enough to hold the answer.
Searching the declaration flags for every word is quadratic in token
count. Profile long declarations before adopting that tradeoff. The
small fixed pack uses 32 bytes per slot plus a four-byte step mask.
The current Rust adapter copies input floats to preserve raw bits.

The no-reviewer and no-remote lane instructions leave Astra 6.3,
Fable and Neon open. No independent confirmation is claimed.

Each of 24 directed mutations failed by output. The generated audit
tried 237 mutations, rejected 232 and left five equivalent changes.
The constant prelude has zero eligible sites. The reasons appear in
mutation-survivors.tsv. Use kmutate with --root . and the command
`python3 oracle/mutate.py keys WORK` from the crate root. WORK is
the absolute path reported by a smoke run.

In 21 paired timings after three warmups, 3,000 assemblies alternating
ordinary and timed modules produced identical checksums in each arm.
K took 42.78% less time than shipping Rust (95% bootstrap interval
42.43 to 43.07% less) but 245.04% more than Rust given the same
prebuilt string (239.59 to 246.54% more). The control reserves output
capacity and copies strings with known UTF-8. K calls the generated
binding twice to query length and then fill a zeroed Vec. The adapter
also validates the UTF-8 it receives. Profile those costs before
considering adoption. The initial results are in oracle/paired.csv at that revision.

The release generator uses seed 849153312. It checked one million
tables, of which 380,634 decoded and 619,366 failed. It checked one
million token streams, namespace expansions, assemblies and pairs of
hashes as well. The process keeps 4,096 static snippet strings because
the public constructor accepts only static source. The earlier overlay
passed the original hourly baked test with a separate archive that
omitted both text units. The fixture checked the link map, scanned
objects and the executable, and matched the production selections.
The two profiles still need Rust macros at downstream call sites.

## Direct validator inputs

A per-test call trace distinguished the four track tests that use
Shader::assemble from the three that inspect literal typing or call
Naga directly. The generated differential now includes the exact
typed and untyped constant definitions and TRACK_WGSL. It compares
assembly bytes and every token range with Rust for all three. The
unmodified tests still check the evaluator result. This provides
no evidence of a K implementation of Naga.

## Lookup checkpoint

The new lookup compares the UTF-8 name first, then each selection word
as a u32. Twelve selection queries use the linked Rust key result,
including words 1 and 256, the empty name, prefix misses and the last
Unicode row. The public Rust map still supplies the ABI input. Re-encoding
it at each lookup adds linear work. Avoid this when preparing a batch.

The initial assembly baseline on 3214567e repeated the same 21 pairs
(oracle/paired.csv at e1ae874726). K took 41.12% less time than shipping Rust and
179.87% more than the flat control. A separate run of the three-arm
benchmark executable reached 2,244,608 bytes maximum resident size
under /usr/bin/time -l. That includes startup and all arms. It cannot
establish allocation parity.

Editing check.sh during the first live differential caused the shell to read a partial line after all 25 faults failed (line 11, p.py: command not found). Repeat from the saved script.

## Builder checkpoint

K merges two sorted streams and keeps the first registration bytes in
a parallel length-prefixed string stream. A conflict compares all 40
payload bytes, emits a counted refusal and keeps the existing pair.
The next image includes all nonconflicting inserts even on a failed
merge. The seven three-operation traces compare table bytes and every
diagnostic byte. They exercise a digest-only difference, a changed key,
empty tables, duplicate registrations, a zero word and u32::MAX.
The adapter carries one opaque image between calls. Sizing and filling
each perform the merge. This is linear per call and can be quadratic
across many inserts. K drops all three intermediate arenas at return.

The decimal writer is local because the lead's provider selection includes
gd_copy and gd_put but excludes the base digit writer. It emits only u32
selection words. Rust still formats the remaining key refusals.

## Snippet checkpoint

rc_scope now allocates Arena[u64] token pairs and Arena[u8] marks,
borrows both for rewriting and returns just one span on shadowing.
Pilot, optimized, forced checks and Wasm agreed on the 44 scope outcomes
including the exact identifier in the original panic. The constructor
consumes ordered reflected names and blend tags. Sixteen constructor
vectors compare both creation modes, digest, count and refusal class.
The host reflects T::shape(), retains static references, materializes
Rust result containers and raises panics from K decisions. Rust's release
game profile checks integer overflow, including the 33rd mask bit.

The first builder sweep accepted eight faults including an unconditional
publication and missing UTF-8 validation. Added short output sentinels,
malformed provenance and a sweep of bounded diagnostic arenas.

## Prepared transactions

Each Rust slot lends one immutable result. K stages successful keys,
joins failures in slot order, discovers the optional pixel entry and
writes RcPreparedKeys only on success. Commit revalidates owner, slots,
offsets and length before publishing any key. The host translates the
result into the live renderer fields. Eight preparations using the
original producer from key_refusals exercise no producers, successful
installs, optional clear, missing and wrong keys. Thirteen additional
diagnostics compare all bytes including stale text and non-ASCII names.
The 22 native and Wasm tests matched. K prepares at most a u32 byte
image. The public facade and the session outside this group still
need the Rust map between calls.


## Shared declarations and provider boundaries

The updated K uses RcShaderSnippet, RcPreparedKeys, RcRow and
RcShaderKeys from the frozen schema. Imports refer to types.lsrk and
the lead strips them only in the scratch join. This leaves the digest,
binary codec, UTF-8 and manifest functions in their existing provider
order. The lead's base text file matched snapshot 007 byte for byte.
The new code uses no private copies of the directory or layout graph
examples. Their reserve-before-publication discipline also works for
these much smaller linear tables.

The slot snapshot and static metadata use generated record bindings.
A large read-only RcPreparedKeys arrives by reference, unlike a small
numeric record that can arrive by value. The first joined compile
failed at keyed.rs:115 with E0308, expected &RcPreparedKeys, found
RcPreparedKeys. The corrected adapter borrows the snapshot. Two early
development runs that edited a running shell script ended in shell
errors after the differential (line 11, p.py command not found and
line 13, syntax error near unexpected token right parenthesis).
Those runs do not count as passing checks.

The mutation sweep found two missing scope contexts and a token at
offset zero. Additional Rust cases include an ordinary builtin call,
a nested declaration in a structure and an early use of effect.
The scanner is deliberately exercised outside well-formed WGSL. Naga
remains a test dependency. Other additions exercise names that resemble
pixel-clear, a word-list prefix containing zero, invalid query counts,
truncated images and a mismatched prepared payload length. The independent
edge replay checks an empty field name, a missing second length, malformed
diagnostic queries and an eight-byte diagnostic arena. That final test
rebuilds the same writer with a bounded arena in the test module only.

## Timing and memory at 29d9d50908

Use 3,000 plain and timed assemblies alternately, one fixed producer
string, rotating arm order and three warmups. The statistic is the
median of 21 paired percentage changes, using the group runner's
10,000 bootstrap resamples. Compare with optimized shipping Rust and
a Rust control with a prebuilt prelude. Each sample must have checksum
236869. Raw values are in oracle/paired.csv. In this shared-machine
run K took 47.12% less time than shipping Rust (95% interval 46.96%
to 89.46% less), and 219.37% more time than flat Rust (207.26% to
225.47% more). Some Rust samples took tens of milliseconds, so this
is a noisy baseline. Do not infer a shipping advantage.

Each arm was then run in a separate process. Peak resident size was
2,228,224 bytes for shipping Rust, 2,113,536 for K and 2,129,920 for
flat Rust (oracle/memory.csv). The same executable includes startup
and binding costs. It constructs the base string in all three modes.
These measurements do not isolate allocations or measure the integrated
renderer. K assembly borrows output and allocates no heap. The host
queries the size, allocates the exact result and checks UTF-8. For the
builder, two passes plus a fresh table for each insertion can become
quadratic. Measure repeated inserts and lookups before adoption.

## Verification at 29d9d50908 using compiler 3214567e

The reference is Exact3 fa6a2bcc with rustc 1.100.1. The group verifies
340 of 566 sites on each target and keeps 226 runtime checks. The
production join verifies 1,927 of 2,514 on each and keeps 587. These
numbers are for portable K under the entry conditions. They do not
prove native emission or termination. All 399 committed vectors match
the Rust oracle. The optimized, forced-check sanitizer, Pilot and Wasm
runs agree on 23 group tests plus two boundary tests. The 38 directed
changes in oracle/seeds.tsv were refused. The seeded release comparison
repeated one million tables (380,634 valid, 619,366 refused), token
streams, namespace expansions, assemblies and hash pairs per category,
plus the three direct track texts.

A shared loan of the builder image initially outlived its last use
(LSR1003). Inline the slice at each read. A counted copy back to live
passed native replay but failed the Wasm Lean cutpoint check. A bounded
gd_copy works on both targets. Arena[u64] has no as_slice (LSR0107).
The token reader now takes the arena by loan. Passing the arena between
calls is still unavailable on Wasm. A record retaining a static name
slice fails LSR1001. The public Rust map, Data reflection and static
references, renderer slots and GPU fields, and definition-site macros
still need their host owners. Rust also renders the unrecorded and
undeclared messages and the list of named parts.

### Generated mutations

Run ./check.sh smoke and use the absolute work directory in the first
line of output. In Bash, from this directory, run

```bash
./oracle/sweep.sh "$WORK" $(sed 's/\.lsrk$//' sources.order)
```

The sweep makes a scratch copy per change, requires a passing unchanged
copy, then replays the tests reaching each file with a Lean development
Wasm build. The graph comes from the unchanged definitions. The default
limit is 40 sites per file. Snapshots on the same pin were run in
batches. After adding cases, the affected files were swept again.
The source of every receipt was compared to the final implementation.
The command exits nonzero on survivors. Inspect oracle/kmutate.tsv and
mutation-survivors.tsv for the seven changes with identical behavior.

| File | Seeded | Refused | Survived |
| --- | ---: | ---: | ---: |
| keys | 40 | 40 | 0 |
| prelude | 0 | 0 | 0 |
| shader | 40 | 37 | 3 |
| keyed | 37 | 37 | 0 |
| snippet | 40 | 40 | 0 |
| tokens | 40 | 39 | 1 |
| scope | 40 | 40 | 0 |
| table | 40 | 39 | 1 |
| builder | 40 | 40 | 0 |
| layout | 40 | 40 | 0 |
| prepared | 40 | 38 | 2 |
| diagnostic | 40 | 40 | 0 |
| api | 20 | 20 | 0 |
| Total | 457 | 450 | 7 |

The 450 include one timeout in the inner Node replay. Forcing the
nested comment opener true at tokens.lsrk line 32 advances two bytes
even with one remaining, misses the equality check for EOF and ran
past 30 seconds. It is counted separately from output mismatches.
The prelude is a single constant with no eligible sites. The oracle
compares the entire literal.

### Integration and infrastructure

The runner checks the original test files byte for byte after staging
the combined adapter. The Cargo run passed 736 tests across 38 programs
for exact-game-render-core and exact-game-2d. Ten were ignored in that
run. The suite includes all eight keys, seven key_refusals and seven
track_text cases. The baked program ran its three negative controls.
The first positive trace filter missed the raster path and stopped with
`AssertionError: ['rc_next_token']`. Tracing all 415 passing suite cases
found four prepass users. The corrected filter includes the pixel clear
attachments. Resumed the trace and delivery stages against the same
compiled binaries, archive and Cargo log. Returning an error in place
of each of the 26 observed bindings broke a passing program. Twenty-five
witnesses are original tests. The other is the lead's independent
direct.rs vector consumer for rc_shader_origin. This detects bypasses.
A wrong successful answer requires the separate differential checks.

The repository gate timed out after 60.01 seconds with
`LLP references and metadata: spawnSync python3 ETIMEDOUT` and
`Gate exceeded its 60-second budget.` The four components passed
individually. The budget checker inspected seven categories, the caps
suite passed 22 of 22, issue format passed and ref-check found no errors
or unchecked references across 337 documents and 2,305 references.

The separately selected hourly test passed in 181.10 seconds. The
eleven-crate warnings check and the nine-crate release consumer used
a separate archive without the prelude, assembly or time splice.
The original test checked the link map, object files, executable and
golden selections, including support/selections.rs. Nine ignored cases
outside this group remain unclaimed. No independent review was run.

The ledger uses the lead's 2,413-line inventory, including a final empty
line per file. The brief counts 2,403 lines. All ten paths reached rung
3 for the work described in coverage.csv. Only shader.rs reached complete
source ownership. Further work depends on the public map representation,
the renderer and device owners, Rust static reflection and the Rust
macro expansion step. The group remains experimental.

## Published registration and slot contracts at aa4e82d684

The earlier numbers above are the checkpoint at 29d9d50908. The
following checks use the merged lead sources and compiler 3214567e.
The merge touched only generated evidence in this group. The first
rerun was interrupted before completion when the lane assignment
changed to the three published contracts for keyed.rs.

The renderer exposes the committed count through SlotRoutes::next.
rc_keys_snapshot takes this cursor, the actual renderer identity,
a loan of the registration headers and the session writer. K calls
rc_slots_new and rc_slot_commit on a private cursor in registration
order. Only a complete matching prefix replaces the output. A foreign
header, duplicate owner, wrong count, unknown selector bit or timed
registration with a plain writer leaves the original output untouched.
A timed session still allows a plain registration. That registration
uses its own selector 0 when rc_selected_words copies its words.
The caller repeats the check at commit, then rc_key_commit compares
the prepared identity and count before publishing. The look routes
are never copied. Each boundary costs one temporary Rust vector of
headers and a linear validation pass. K scratch for this check is
constant in the number of slots.

rc_bundle_append and rc_selected_words now consume RcSelection.
The name is supplied separately as a single string, so only the word
range is used. K first validates the start and then the count against
the remaining words. An empty range at the end is valid. Tests also
exercise an interior range, an overlong range and u32::MAX as the
start, and check that failed calls cannot change output bytes.
The standalone runner stages the shared sources unchanged and strips
imports for the same joined layout used by the lead. The separate
imports.lsrk check replays the registration test with actual sibling
imports, including the imported row array. It earns no extra case.

The release differential constructs 256 renderers using the unmodified
Rust Renderer, Registrar and Producer APIs. Each has eight registrations
and one of the 256 possible timing masks. It draws a million seeded
input cases from their selections, varying renderer identities, the
chosen slot and surrounding words. It checks the cursor and compares
the exact returned words with Rust. The million generated shader tables
lend each selection as a nonzero subrange with decoy words on both
sides. There were 380,634 accepted and 619,366 refused decodes.
The other million-case comparisons for token spans, namespaces, modules
and hash pairs agreed as before.

The group approved 358/599 sites on both targets with 241 residuals.
The production join approved 1,943/2,546 with 603 residuals each.
All 399 vectors matched. The 25 main tests and two additional edge
tests passed the three native arms and Wasm. The sibling recheck passed
on all native arms. All 41 directed mutations were refused.

The initial snapshot declaration failed with LSR0002, expected
parameter name, found `out`. Renamed the loan snapshot. The reduced
oracle first stopped at refusal.rs:72 with “registered a pipeline of
role Color without a fragment stage”. The producer now supplies both
stages. The corrected 1,024-case trial passed. A first full run stopped
at `AssertionError: ('timed', 'dst[src.len+1]=0')`. That fault now
changes the same second timing word relative to selection.count.
New faults alter publication, timing admission and the selection start.

The only edited K sources were keyed.lsrk and keys.lsrk. Both passed
their unchanged controls then refused 40/40 generated mutations each.
oracle/slot-sweep.json records the compiler pin and SHA-256 inputs.
The other eleven files retain their receipts from 29d9d50908 on the
same pin. The combined record is 453 refused out of 460, including
the earlier token timeout and seven documented equivalent survivors.
The repository gate passed in 40.11 seconds, including 22 caps tests
and 2,371 checked references in 337 documents.

The unmodified render-core and exact-game-2d programs passed 736 cases
in 38 programs, with ten ignored in the ordinary run. The integration
test detected 27 individual early returns. It then replaced the result
of each successful keyed.rs binding plus rc_bundle_append. All eleven
controls failed their positive witnesses as required. This covers the
new snapshot, both range consumers and the registration selector.
rc_shader_origin still uses direct.rs, the other controls use original
Rust tests. The controls live only in the test binding.

The updated bench runner uses the same shared units as replay. The
21 paired checksums were again 236869. K assembly time was 46.53%
below shipping Rust (95% interval 45.02 to 68.03% below) and 167.76%
above Rust with the prebuilt prelude (125.77 to 701.19% above).
Peak resident sizes were 2,228,224 bytes for shipping, 2,097,152 for
K and 2,113,536 for flat Rust. The wide intervals and shared load
limit the conclusions. The benchmark does not time the new slot scan.

The separate hourly baked test passed with the delivery archive. Its
eleven-crate warning check, link map, object scan, executable scan and
golden selections all passed. The full ./check.sh exited successfully.
No coverage row rose. The current shared contracts lack the live
registration payloads and an operation for publishing all resident
keys with the renderer and GPU. See NOTES.md for the requested loan.

## Independent audit preparation at 6f0615b385

The current ledger supersedes the inventory-based totals above. Counting
newline bytes gives 2,403 lines in ten files. The 32 lines of baked.rs
are entirely Rust. The profile filter in oracle/baked.py changes the
contents of the K delivery library but implements neither the Rust macro
nor the empty method. They are now untouched at rung 0. The check
compares the complete baked.rs file across the overlay boundary.
The three scanner controls in baked_warnings.rs run in Rust. The separate
hourly test links the K archive and exercises the selection collector.
The other four source files and five test paths account for 2,371 lines
at rung 3. The source split is shader.rs complete (176) and keys.rs,
keyed.rs and snippet.rs partial (711). Rungs 1, 2 and 4 have no rows.

The public tuple field remains mutable from downstream Rust and must
reflect deletions, reordering and edits between calls. The input to K
therefore comes from the live map. K keeps the builder image and checks
and publishes a complete prepared image. The renderer still supplies
slot answers, formats some named failures and publishes GPU state. The
shared header API does not expose a mutable key field. The snippet type
still lends static strings and derives Data shapes in Rust. These are
the remaining partial rows. No K source uses an untyped floating
literal in arithmetic. The sole literal is bound to a local f32 in
snippet.lsrk. The obsolete invariant sites in vendor copies are outside
the group and renderer joins. No new live call was found in the silent
findings list.

The runner takes tools and scratch directories from the environment.
The first archive preparation was stopped before running any checks to
remove the baked.rs credit and add a public client. The next one used
git archive HEAD piped to tar in a new directory. Its K build had no
RUST_TREE, EXACT3_BASE, LANE_ROOT or KPORT. The comparison used the
pinned RUST_TREE. The standalone runner uses a disposable render-core
copy for generated files and compares the ledger to the pinned Rust
files. The shared manifest's inventory uses the extra terminal row
convention. Its temporary copy of coverage.csv has that unit only after
checking both conventions against the same Rust bytes. The direct lead
manifest still needs the change in NOTES.md. No other group or shared
script was edited.

The adapter checks the u32 representation of byte lengths before
allocating output buffers. Offset pairs are split into a high and low
word. The prepared refusal bit is removed before the length conversion.
The probe in oracle/facade.rs registers two producers with identical
sources to exercise first-match diagnostic ownership. It also runs
scope, packing and blending without a GPU. Both the original and joined
builds use Cargo artifact messages for the public client. That client
is additional evidence and earns no Rust test-file coverage.

The new native differential varies the exact IEEE 754 words of two
generations and a phase. Its fixed prefix includes signed zeros,
subnormal values, infinities, NaNs and both neighbors of one. The byte
image and selected step words match bit-for-bit. Arithmetic NaNs match
by class, with all other results compared by bits. A short trial of
1,024 cases passed, including 79 arithmetic NaNs. Boundary cases
collide wrong input length with a shortage of slots, mask overflow and
a short destination. Failed packs leave the sentinel bytes unchanged.
Additional cases cover maximum slot counts and precedence of shape,
declaration and representation failures. Line mapping includes the
first 512 indices and values near usize::MAX.

The mutation replay consumes the same K, fixed vector bytes, Wasm
runner and test graph as the previous checkpoint. Neither the new
native differential nor the Rust facade is an input to that command.
oracle/mutation-inputs.json records the two receipt revisions, pins and
input hashes. The check verifies them and the seven explanations.
The sweep driver now tries a single file's reachable tests first,
then all replay tests for survivors, with one job and at most 40
faults. The committed prelude constant has no candidate mutation.

The archived bench ran 21 pairs of 3,000 assemblies with checksum
236869 in every arm. Median K time was 42.92% below shipping Rust
(95% bootstrap interval 42.07 to 43.85% below) and 121.95% above
flat Rust (111.92 to 127.85% above). Separate peak RSS measurements
were 2,228,224 bytes for shipping Rust, 2,097,152 for K and 2,113,536
for flat Rust. This measures assembly on the shared host only.

The archived build verified 44 functions per target, with 358/599 Lean
sites approved and 241 residuals. Both joined builds approved 1,943
of 2,546 with 603 residuals. The checks passed 399 oracle vectors
in 25 replay tests and two extra tests on three native configurations
and Wasm. The sibling import recheck passed once on the three native
configurations. All 41 directed K faults were refused. The seven
million-case categories agreed, including 46,621 arithmetic NaNs,
380,634 accepted and 619,366 refused decodes. Three direct track inputs
also matched. The regenerated unit and unmutated test hashes match the
last slot sweep.

The original render-core and 2D tests reported 736 passes in 38
programs and ten ignored cases. Those include all eight keys tests,
seven refusal tests and seven track text tests among the passes.
The overlay's test build warned about unused test helpers above and
give in poses.rs and an unused exact-gpu-manifest dependency after
moving hashing to K. The source trees in the overlay and the original
had byte-identical tests for render-core, 2D and post. The joined
renderer and original renderer gave the same client output, including
the first producer and 125 generated lines. All 27 skipped-call and
27 altered-answer controls failed their positive witnesses. Of these,
26 bindings were observed through original tests and shader_origin
through the public client. The standalone client also exercises the
four snippet calls when a GPU is absent.

The first repository gate stopped after 60.01s with
“LLP references and metadata: spawnSync python3 ETIMEDOUT” and
“Gate exceeded its 60-second budget.” All four components passed
separately, including 22 caps regressions and 2,371 references in
337 documents with zero errors and zero unchecked.
A second npm run check reached the same reference timeout at 60.02s.
The separate baked_shaders_compile_clean_and_probe_links_zero_wgsl_or_naga
test passed in 152.23s, including the warning check, object and binary
scans, link map and golden selection output. The archived check exited
zero. A comparison of contents, modes, paths and modification times
across the entire extracted tree found zero changes in 68,769 files.
The evidence and benchmark samples were copied from the staged outputs
after their respective commands exited. This run was on macOS arm64.
Linux x86-64 remains untested on this machine.

## Independent findings at 9103dc16d5

See AUDIT-RESPONSE.md for the finding-by-finding changes. I reproduced
the two comment spans from the unmodified Rust tokenizer and included
five controls. The first fast run of the new vectors refused the T3
mutation at laser_test_rc_token_0. A separate generated run on T3
failed at seed 9600575374594121554. It returned a nonzero span where
Rust reported EOF.

The first size-probe draft failed to compile with E0277 because its
count shared a name with a vector of snippets. After renaming that
variable the old shader adapter failed with OverflowTrap. A preliminary
70,000-byte test cap also caught the new 65,536-byte part plus a timed
4,737-byte prelude. The final artificial limit is 71,000 bytes per
loan. A direct comparison under this same cap reproduced OverflowTrap
with the old code and passed all 22 cases with the new code. The
largest body tested by this probe has 1,048,576 bytes. The assembled
vector has host-sized indices, with extra scratch of at most 70,273
bytes when the source needs more than one part. Each part still goes
through K. This does not extend the u32 limits of separate table,
snippet and diagnostic entry points.

Two partial rows made progress. The K diagnostic writer now owns
the text for selections that were never declared and registrations
that were never recorded. The private Rust helper bodies in keys.rs
and keyed.rs supply eight vector answers. The public client checks
the same two failure modes by preparing the table on real renderers.
Malformed declarations, invalid diagnostic tags and short writes are
also covered. Two additional directed faults alter the new messages.
The four previous host boundaries remain the public map, publication
into renderer and GPU storage, static field references with Rust Data
reflection, and definition-site Rust macros. The list of named parts
is still appended in Rust.

Only the token and diagnostic replay cases changed. The two new
kmutate runs used the unchanged baseline, one job, --max 40 and
--fast. The sweep returned 1 for the single survivor. The line 21
EOF change is the same documented equivalent in mutation-survivors.tsv.
Its unchanged and mutant cases return token zero. The diagnostic run
refused 40/40. The 380 other receipts retain their prior pins. The
combined set has 460 entries with 453 refused and seven equivalents.
The replay exported by the archive matches the fresh unit and test
hashes from the sweeps.

The assembly benchmark from archive 5d1d06bdd9 ran 21 pairs. Every arm
had checksum 236869. Median K time was 45.63% below shipping Rust
(95% bootstrap interval 45.26 to 46.36% below) and 185.08% above flat
Rust (129.98 to 209.57% above). Peak RSS in bytes was 2,228,224 for
shipping Rust and 2,113,536 each for K and flat Rust. This small input
benchmark measures the existing K entry and does not measure chunking.

The first archive rerun at 5d1d06bdd9 passed the 736 Cargo cases and
both sets of 27 binding controls. Baked delivery failed after 25.80s
in exact-gpu-metal with “cannot execute tool 'metal' due to missing
Metal Toolchain”. Xcode's shim reported the same error from its
version command. Both metal and metallib were already present on a
sealed Apple MobileAsset volume. The compiler identified itself as
32023.922 and produced a 4,322-byte library for the original clamp
kernel when given the SDK from xcrun. The updated runner supplies
the Rust build's EXACT_METAL_TOOLCHAIN and EXACT_METAL_SDK_MACOSX
only where Xcode needs that fallback or the caller specifies an
override. The lookup has no fixed mount path. The first tree
comparison found zero changes in 76,860 files despite that failure.

The rerun from archive a76d80a527 completed on macOS arm64 with
the compiler at 3214567e and rustc 1.100.1. The committed vendor
bytes matched base snapshot 007. The K-only build and full check
left 76,861 files unchanged. Lean approved 363 of 606 group sites
and 2,241 of 3,005 joined sites per target. No prior approval total
fell. The 422 linked vectors, 26 replay tests, two edge tests,
sibling recheck, 43 directed mutations and the separate T3 control
passed. All seven million-case comparisons agreed with Rust and
the 22 bounded part tests passed. The original 38 programs passed
736 cases with 10 ignored during the regular run. The separate
baked delivery probe passed in 65.66s with the installed Metal tools.
Every one of 27 skipped calls and 27 replaced results failed its
control. The restored tests.lsrk and tests.wasm matched the clean
baseline. All 41 mutation input hashes matched. The receipt checks
reported 453 refused and seven equivalents. No coverage row rose.
