# Shape checks

## Inherited arm64 experiment

The findings through the next Linux heading describe the previous
experiment. The current reruns use [evidence.json](evidence.json).


[observed] Returning a slice into a keyword table produced LSR1002.
The suggested project parameter failed parsing. Returning KsSpan
keeps the borrow at the caller. The unchanged provider declarations
are selected in dependency order in oracle/provider.py. The first
selection omitted SvgPoint and base_m_ldexp, producing LSR0101 and
LSR0102. Adding SvgPoint to the roots and including the shared math
dependencies fixed the build. There is no private math implementation.

[observed] The first direct platform comparison gave this difference.

```text
assertion left == right failed: clip 107310 "path(\"M0 1A251.214e13 6 45 0 1 2 3\")"
left: Some(("path(\"M 0 1 C -0.21277429 0.7987118 -0.21277429 0.7987118 2 3\")", 0, 2))
right: Some(("path(\"M 0 1 C 0.17785071 1.1893368 0.17785071 1.1893368 2 3\")", 0, 2))
```

[observed] The arc with the large radius and all other generated
inputs agree with the original Rust grammar on libm 0.2.16. On
macOS arm64, 309 of 607 tangent and 12 of 1,214 acos calls in the
generated run differed from libm by one ULP. The other measured
functions agreed. The fixed example also saw 135 one-ULP powf
differences in 9,585 calls. The platform ceilf agreed on 340 calls.
The complete function counts are in evidence.json.

[observed] The initial integrated build kept an orphan doc comment.

```text
error[E0584]: found a documentation comment that doesn't document anything
  --> kernel/style/src/clip.rs:60:5
60 |     /// Canonical CSS, also used on the wire.
```

Selecting the whole method including that comment fixed the overlay.
All 1,048 example results then matched on both sides. The first
focused replay passed 45 tests on native O3, ASan and UBSan, and Pilot.

[observed] The generated run accepted 291,626 corner inputs,
325,431 basic shapes and 170,905 clips out of a million each.
The corner sweep refused 38 of 40 initial mutations. It exposed a
missing positive infinity case and an unchecked lower bound in the
invalid UTF-8 probe. The latter uses a lone continuation byte.

[observed] After all 27 mutation checks passed, the Wasm stage
refused the joined replay.

```text
error: wasm32 Lean certify gate failed (3271/4759 sites Lean-certified)
replay.ks_replay_shapes (function 760), declared on K line 9713: Lean cutpoint check failed. Function not proved. See loops on K lines 9722, 9739, 9765, 9770.
```

Splitting the outline loops into a separate function certified the
expanded focused replay on Wasm. The 1,183 examples include 45
more strings tested by all three parsers. The new replay now
distinguishes both previously surviving corner changes.

[observed] The shape sweep refused 39 of 40 changes. Switching the
keyword permission for a position coordinate survived. Both
`circle(at closest-side 0)` and `ellipse(at 0 farthest-side)`
must fail. A negative length is legal at that position. The direct
coordinate test now rejects either boolean change.

[observed] The outline sweep refused 37 changes immediately. The
zero-axis boundary now includes both a continuous corner with
horizontal radius zero and a superellipse with exponent -200 and
vertical radius zero. The unmodified Rust path starts at (0, 0)
and has five segments in either case. Both possible comparisons
changed from <= to < fail the new test. The other two surviving
changes are equivalent. See mutation-survivors.tsv.

[observed] The K clip path consumes the SVG provider's segment table.
The selected color comparison dependency uses the provider's platform
tie constant for the host. The arm64 run used platform.lsrk.

[observed] A clean scratch copy of the production build with
LANE_ROOT, RUST_TREE, EXACT3_PIN and EXACT3_BASE unset produced a
413,040-byte native archive and a 401,136-byte Wasm module. The K
source and both artifacts were identical to the integrated run.
The staged repository passed 22 budget tests, issue format and the
reference check on 271 LLP documents.

[observed] The initial clip sweep caught 30 changes and missed ten.
The new guard tests reject seven more. The remaining three have
equivalence arguments in mutation-survivors.tsv. Across the four
sweeps, 144 changes failed immediately, eleven more failed on new
cases and five were equivalent. No change timed out. The post-harvest
guards and collapsed-axis cases passed in a separate 57-test replay
with all three arms and on Wasm. The crate check includes them.

[observed] The standalone check passed 395 joined tests on native
O3, ASan with UBSan, Pilot and Node Wasm. It reproduced 10,551
examples including 1,183 shape vectors, refused all 27 hand-seeded
changes and distinguished all 73 skipped bindings. Both builds
passed 153 style and 30 dependent tests. Native and Wasm recorded
2,244 Lean approvals and 1,001 residual checks each. The suite
included the seven unchanged corner tests. Coverage is partial for
all three implementation files. See coverage.csv.

[observed] The timeline integration removed host dispatch from
oracle/provider.py. Every host now uses the same provider file
platform.lsrk for the extrema of nonnegative SVG magnitudes.
This is the same source used for the original arm64 measurements.

## Focused Linux replay

[observed] The lead's snapshot 007 and pinned compiler rebuilt the
inherited grammar, geometry and SVG provider in a focused join. All
1,183 records reproduced on Linux, including the seven corner test
inputs. The 57 replay functions passed on the three builds. Platform
powf differed on 118 of 9,585 inputs by one ULP. This checkpoint makes
no integrated claim on the current checkout.

## Owned values and projections

[observed] The first typed replay failed on all three builds with
`test_ks_shapes_576 0 0`. Clearing the position bit on every six-word
row cleared the rule of a two-point evenodd polygon. Testing the
geometry tag fixed the error. The same Rust inputs now compare each
geometry word, URL byte, command letter, arity, argument and CSS byte.
The pinned source also supplies the seven keyword triples, continuous
curve constants, refusal strings and the two generated 64/65 point
polygons from the original unit tests.

[observed] After moving two word comparisons into ks_shapes_bits the
60 tests ran under Node Wasm as well as native, sanitizers and Pilot.
All 1,208 answers matched. The generated differential compared a million
attempts per grammar. The current build records its own libm differences.
The overlay reproduced all answers and detected 24 skipped bindings.
The runner uses the lead's workspace, pinned lock, snapshot check and
provider hooks. Helpers for number conversion, geometry, SVG parsing
and Unicode are unmodified parts of the parent vendor snapshot. No
examples or provider code needed copying into this group.

## Numeric boundaries

[observed] The first four-pair signed-zero probe failed with the
following output from the optimized stock crate.

```text
assertion `left == right` failed: zero tie 0.0 -0.0
  left: 0
 right: 2147483648
```

[observed] On x86-64 the pinned optimized Rust minimum returned the
second operand on either zero tie. The original K took the first.
The radius limit now chooses the second on that host. Both widths
of signed zero select negative zero on the AArch64 branch. Clamping
a dimension against positive zero now returns positive zero for a
zero input. The generator probes all four pairs using black-box
inputs and the original Rust function. This machine exercises the
other rule through K vectors only.

[observed] The first skipped-call audit compared all 24 binding names
in the adapters with the observed calls and rejected each individual
skip. The first hand mutation of the URL upper bound survived because
the replay passed a scratch buffer larger than the ID. An exact-size
view now follows the one-byte-short probe. The raw sweep and its cache
are generated on the final join. A run in progress when the zero-tie
difference was found was stopped and discarded.

## Timing and memory on Linux

[observed] [Final samples](baseline.json) cover 100,000 calls after
5,000 warmups per process. The ten CSS inputs in
[bench.rs](oracle/bench.rs) include accepted and refused cases for
each parser. Both release builds first printed identical complete
answers. The measured loops use the same Rust caller, retain the
same checksums and include allocation, ABI crossing, serialization
and drop. The native K archive and Wasm module were byte-identical
to a separate build with the Rust tree variables unset.

[observed] The medians of nine processes were 80.90 ms for Rust,
81.85 ms for a second Rust control and 117.09 ms for the K adapter.
The median of the nine paired changes was +42.49%. Median peak RSS
was 2.25 MiB for each Rust control and 1.50 MiB for the overlay.
A preliminary pass before correcting the zero probe gave +85.15%.
Other builds ran on the same host. These are process high-water
marks and noisy timings. They cannot isolate heap or stack traffic
or establish a speed change between revisions.

[inferred] Retain shipping Rust. Profile the repeated parser calls
on retries and the cost of the temporary tables at integration time.
The sample is too small to separate numeric writing, path parsing
and projection costs. No language change follows from this run.

## Joining the other groups

[observed] The root metadata check failed independently of the shape
build. Running `shared.waiting()` at the style root produced

```text
File "oracle/shared.py", line 70, in waiting
    assert requested.pop((name,p))==item['kind']
KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')
```

[observed] The environment ledger lists cells.rs as complete and the
lead's SEAMS.tsv still lists it as waiting. The shapes changes to that
ledger are specified in [NOTES.md](NOTES.md). The group driver checks
the production join built by the lead's source selector. It verifies
and tests the focused graph, exercises the unchanged Cargo tests with
only this group's bodies replaced and makes no crate-wide claim.

[observed] The SVG command writer and command accessor now share the
same KsClipCommand from shared/records.lsrk. The caller lends a complete
seven-word row. The three view fields select the ASCII verb and operand
span without conversion through CSS. Corner words retain every binary32
payload, including the two zeros. The live value of ShapeOutside drops
authored position while a clip keeps it. The adapter retains the K prefix
through its final read and materializes Rust references on demand.

[observed] The first sweep after adopting the command record failed the
equivalence check. The unaccounted clip lines were 33, 55, 79 and 147.
Line 33 duplicates the shape parser capacity guard. The other three
mutants survived because a wrong quote was never the only defect in
the path, an invalid tag was paired with an invalid verb and the equality
test never compared two empty clips. The additional variant-boundary test
isolates each. The failed run and its stale cache are superseded by the
replay and raw mutation results for the same final K sources.

[observed] The in-flight integrated check correctly rejected stale
results after the additional clip test landed. Its final line was
`AssertionError: refresh with ./check.sh sweep`. Both Cargo comparisons
had run successfully. The cache key includes the compiler revision,
focused join, replay, vectors, resolved provider selectors and vendor
sources. A successful group run must reproduce that key and account
for every survivor in mutation-survivors.tsv.

## Final Linux result

[observed] The [focused check](evidence.json) passed on x86-64.
Lean approved 713 sites and retained runtime checks at 412 on each
of native64 and wasm32. The joined production style source passed
name and type checking. All 62 replay tests passed on native O3,
ASan with UBSan, Pilot and Node Wasm. The two example runs matched
all 1,208 records. The generated differential accepted 291,626
corners, 325,431 basic shapes and 170,905 clips in one million
attempts each. The reference uses libm 0.2.16.

[observed] The refreshed sweep refused 154 of 160 mutations.
[Six equivalent changes](mutation-survivors.tsv) survived. None
timed out. The replay refused 40 of 40 hand-seeded faults. Skipping
any one of the 24 adapter bindings failed the example or changed
its output. Stock and the focused overlay each passed 153 style
and 30 exact-svg-file tests, including all 12 assigned cases.
Both suites reached the K shape and clip parsers.

[observed] The three implementation files and one replayed test file
account for 1,108 lines at rung 3 within the group. The shared SVG
provider requires each table to fit a u32 word count. Larger paths
would need paging and were outside this run. The whole-crate check
still requires the lead's waiting-list update.

## Source archive audit

[observed] The compiler binary and environment agreed on Update 7.
The silent findings table classifies both style hits as false alarms.
The outline now uses typed f32 operands for the half-width, cubic
weights and superellipse arithmetic. New Rust inputs cover adjacent
step counts, an infinite radius, a NaN payload, competing corner
errors, subnormal lengths and malformed path quotes. The new inputs
preserve every earlier vector. Only NaN sign and payload may differ.
The platform probe counts two NaNs as equal and counts their calls.

[observed] The source export exposed a dependency on the repository
metadata in the old compiler check.

```text
fatal: not a git repository (or any parent up to mount point /var/cache)
Stopping at filesystem boundary (GIT_DISCOVERY_ACROSS_FILESYSTEM not set).
```

[observed] The check now reads the executable's revision and records
the host Rust version. The runner compares the full test name sets
on Wasm and native. Its reports and regenerated mutation results
go to scratch. The versioned JSON files are snapshots of those runs.

[observed] The latest [paired measurements](baseline.json) gave
77.08 ms for Rust, 71.37 ms for the second Rust run and 115.37 ms
through K. The median paired change was +51.94%. Peak process RSS
medians were 2.25 MiB on both Rust runs and 1.50 MiB through K.
The earlier timings above describe a previous run. A separate
K build with the Rust variables unset produced the same artifact
hashes as the measured builds.

[observed] The first audit sweep refused 36 of 40 clip faults.
Two new survivors were `rule>1` changed to false at clip line 69
and `a.tag==1` changed to false at line 149. An invalid command
hid the invalid rule. URL equality only had unequal inputs. Using
a valid command with both rules 1 and 2, then comparing two equal
URL IDs, caught both. Only the clip sweep was rerun for this change.
The two remaining survivors have equivalence arguments.

[observed] The first manual pass stopped with `AssertionError: point`.
The typed half constant matched four declarations after joining
the providers. The seed now changes the unique diagonal call from
half to one. The harness still demands exactly one replacement.

[observed] The full check passed in a fresh `git archive HEAD` of
4aacae0aab on Linux x86-64. The export had no Git metadata. The
target and compiler cache directories were new. The aggregate SHA-256
over the paths, contents and modes of 76,867 exported files was
`5f3ca60ff195c34da03a2c2867279f7de38b249b54706f16d316350f28da759b`
both before and after the check. The native archive and Wasm module
matched the separate Rust-free builds byte for byte. The host could
exercise arm64 zero handling only through synthetic vectors.

[observed] The [archive results](evidence.json) include 68 named
tests on native O3, sanitizers, Pilot and Node Wasm. Lean approved
713 sites and retained 412 runtime checks per target. The example
matched 1,270 vectors on both builds. The three million generated
comparisons passed. The platform powf differed by one ULP on 118
of 9,932 calls. All 24 skipped calls and 40 hand-seeded faults were
detected. The four fast sweeps refused 154 of 160 mutations with
zero timeouts and six documented equivalents. The stock and overlaid
suites both passed 153 style and 30 exact-svg-file tests. The
four assigned paths retain their group rung 3. The outstanding
shared waiting-list issue still belongs to the lead.

## Shared records and callbacks at 6af607bf61

[observed] The lead's waiting lists named three files already
marked complete in the shapes ledger. I took shape.rs, corner.rs
and clip.rs in decreasing physical length. The coverage change is
zero lines. The three commits replace the remaining Rust record
decoding, link decisions and command spans with shared K calls.
The overlay copies the public constants from a K executable and
passes registration events to a synchronized KsGrammar. Rust still
lends buffers and caches the two borrowed public projections.
The existing filter handler remains in place.

[observed] The unmodified style metadata blocks both the API generator
and the waiting-list check. The storage ledger has a header and zero
of its twelve assigned paths. The two failures were

```text
oracle/groups.py:25 in groups
AssertionError: storage
oracle/ledger.py:14 in rows
AssertionError
```

[observed] In scratch, omitting only that header under the open-group
rule lets the unchanged generator select entry_parsers and effect_link
together. The production join passes laser check. Importing only
the functions in the sibling probe failed with LSR0203 for KsGrammar
and KsEffectParse. Importing the signature records from the same API
fixed the probe. It checks initially unlinked web sessions, independent
registrations, the clip result and the shared flags on all four builds.
The first benchmark build gave E0308, expected KsGrammar and found
&KsGrammar or &MutexGuard. Passing the small record by value fixed it.

[observed] The initial sweeps rejected 38/40 shape, 39/40 corner and
38/40 clip faults. New tests reject keyword inset radii, malformed
none headers, a missed invalid byte before an open parenthesis,
a rejected exact-end URL span and a shifted invalid command. The
[follow-up results](oracle/sweep.json) report both operator positions
where the mutation listing was ambiguous. All five survivors failed
the new tests. The original TSV files are preserved as raw results.
The unchanged outline source retains 38 refusals, two equivalences
and eight manual controls. The other 42 manual faults were retested.

[observed] The combined runner had omitted the two clip cases used by
the standalone test. I added both those cases and the three boundary
tests to its fixture. In a disposable group run, all 74 tests passed
before seeding command_offset and word_span. Both were refused.
The resulting control source matched the standalone replay byte for
byte. Refreshing the runner hash changed no mutation command, K input,
vector or raw sweep row. The original file-set digest was
`e6f2031bfc3be13d89910acf3b9f09fc921b64ccdfb1e27eb904c22abd90226c`.

[observed] The [benchmark](baseline.json) gave 97.60 ms for stock,
105.63 ms for the Rust control and 162.25 ms for the K overlay.
The median paired change was +56.74% over nine runs. Median peak
process RSS was 2.25 MiB for both Rust runs and 1.50 MiB for K.
Timing includes conversion, allocation and synchronization.

[observed] The final [group check](evidence.json) passed on Linux
x86-64 at compiler 3214567e and Rust 1.100.1. Lean approved 796
sites and kept 480 runtime checks per target in the larger join.
A standalone K build and the benchmark matched both artifact hashes.
The 74 replay tests and one callback probe each passed on optimized
native, ASan with UBSan, Pilot and Node Wasm. All 1,270 vectors and
three million generated grammar comparisons matched. The platform
powf differed from libm by one ULP on 118 of 9,932 calls. All 33
skipped calls and all 33 altered answers were detected, including
the three calls used to generate constants. Stock and overlay each
passed 153 style and 30 exact-svg-file tests. The outstanding lead
metadata issue limits these results to the four assigned rows.
