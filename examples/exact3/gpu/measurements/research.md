# Measurements experiment

[observed] The first slice compares the single-bar decision with judge_by
from the pinned path module. The 74 cases include both sets of thresholds,
adjacent binary64 values, missing pairs, nonpositive and nonfinite times
and seeded pairs. Changing strict greater-than to inclusive failed eight
cases. The local macOS SDK initially failed to link with lld 21
(`unknown target arm64e.x1-macos`). The runner selects Xcode ld in scratch
for native test links. No compiler changes.

## Admission records

[observed] The path modules have two real consumers. The driver copies
the GPU workspace, appends the original inline tests without any changes
to the adapter and preserves frame_bar_tests.rs. The module's 15 tests,
Vulkan's 46 and Metal's 17 include overlapping cases. Both stock and
adapted runs passed. A separate capture pass logs calls made by the
tests, deduplicates full records, adds both phones and Metal, and runs
the pristine judge on all 134 inputs. Each K build compares every frame
line, every finding and every cold reading. The compressed fixture keeps
the original text, including tabs and malformed lines.

[observed] K uses a numbered bank of 24 slots per executor. The number of
rows and the presence of each slot detect duplicates independently of
arrival order. Whole cycles and a low half bit cover the 65-bit sum.
The two 32-bit products and carries avoid loss in the verdict. The ratio
rounds to binary64 before decimal formatting. The base 007 number and text
helpers supply decimal parsing and UTF-8. Local helpers implement fixed
precision formatting, whitespace splitting, ranking and diagnostics.
A join keeps the borrowed row slices and returned records local. Raw
integer record imports alone cannot express those signatures.

[observed] The threshold baseline in oracle/bench.csv alternates nine
pairs of separate optimized processes. Both count 100550 misses in
200000 calls. Median time was 375000 ns Rust and 552542 ns K, with
2080 KiB peak RSS each. K includes a library call. Rust can inline and
remove temporary vectors. This shared-machine sample measures neither
the full parser nor adoption parity.

[observed] An early adapter truncated manually constructed Work values to
the record domain. The final ABI splits both u128 values into high and low
words. Four base-2^32 limbs suffice for the scaled low product, and the
carry selects checked overflow. The 41 wide vectors include checked and
wrapping modes, ties, a zero denominator and the top of the u128 range.
The host selects checked arithmetic in debug builds. Rust configurations
that independently override arithmetic checks are outside the comparison.
A committed Unicode transition table represents the pinned standard
library's string Debug escape set. The check regenerates this property for
every scalar. The K formatter performs the escaping itself.

[observed] gm_readings returns classified errors and the failed byte span.
The launch parts assertion carries its original line. Some other malformed
inputs return the failed line through the adapter where Rust reports a
parse, indexing or assertion diagnostic. Rejection is checked independently
from the exact payload. This leaves admission partial.

## Recordings and host requests

[observed] The two builds use separate joins. The admission and manifest
helpers would otherwise collide. The second join vendors the existing GPU
device schema, lifecycle, shader and wire helpers, web fixture frame builder,
manifest reader and record codecs, and base snapshot 007. K constructs
recordings directly, packs the two sets of fixed registration fields and
splices in the three caller-controlled fields. The Rust test workspace
exposes the manifest library's private structural reader and writer for
marshalling. The public validating loader would reject intentionally
unsealed constructor inputs. Neither registration calls a bake.

[observed] K issues submissions, polls, sleeps and yields. It checks replies,
keeps the ready set as 24 bits, selects the last successful read by token,
counts exact RGBA values and chooses the timeout boundary. The host owns
device resources, byte buffers, actual clocks and sleeping. The portable
tests supply clock values directly. The native host compares panic versus
success, poll and submit counts, encoded frame hashes and final bytes. It
does not compare panic strings or require identical wall times. Sorting
uses a local heap over total-order bit keys. The median arithmetic follows
K float semantics for NaNs.

[observed] The separate bake_measurements example stops in unmodified Rust
at painter/examples/bake_measurements.rs:56:5 with
"assertion `left == right` failed: painter fixture registration must match the bake".
The registration says Texture where the bake says TextureUnfilterable.
The pinned registration remains the constructor oracle. The GPU tests
themselves pass with four upstream ignores in bars.

## Evidence and limits

[observed] The unmodified Metal bars test prepares 24 pipelines, corrupts a
library, restores it, registers the result and calls first. The Metal
no_translator target uses quad_frame. The Painter memory_and_seeds target
actually submits canvas and read recordings and drains real replies.
Stock and adapted runs passed 2, 1 and 12 tests respectively. Quads ran
against live Metal and wgpu, with identical wgpu.frame SHA-256. Both
examples exercise the pixel assertions. These clients are examples, so the
two registrations and quads.rs only claim rung 2. Neither the original
Painter failure nor the four ignored performance tests count as passes.

[observed] A million deterministic small records matched row recognition,
six unread results, admissions and launches on the native ABI. They mix
sixteen input families and do not replace the captured complete records.
A second million mutated EGPU inputs included repaired checksums. Both
decoders accepted 405270 and rejected 594730. Accepted inputs had equal
read counts. No platform transcendental functions were needed.

[observed] The 33 initial kmutate samples used seed 17 and three faults in
each executable K file. Six survived. The targeted suite now refuses the
short load output, nonfinite time, verdict buffer, capacity limit and signed
process faults. The unchanged structural validation after gm_variant
construction is redundant for valid loans. The Unicode revision required
another three text samples, one of which removed only an early exit from
decimal division. Both equivalent changes are in mutation-survivors.tsv.
The samples are deliberately limited and are not an exhaustive mutation
audit. The fixed suite seeds one fault per copied call path and demands
each named case fail. An initial cycle comparison mutation needed an exact
tie. A short words loan needed a sufficiently large text buffer to isolate
the refusal. Both controls now fail for the seeded changes. Discarding
gm_judge's status in a disposable adapter failed two original tests.

[observed] The 447 three-build cases comprise 74 threshold cases, 134
frame results, 134 report groups, 41 wide-count cases, 10 boundary tests,
27 fixture cases, seven private session cases and 20 scripted traces.
In the host comparison, the original and replacement receive identical
poll batches. The portable replay compares success, submissions and polls
and checks publication tokens. The native replay additionally hashes
the submitted bytes and outcome. Seeds and wire checks do not prove the
absence of defects for adversarial records, noncanonical NaN payloads or
clock and serial overflow. The two Lean runs leave residual checks in both
libraries. Keep those checks enabled.

[observed] Compilation uses the version from the lane environment. Record
imports alone did not cover all shared return types. Early probes failed
with unknown u128, unsupported function-typed fields and unknown panic.
The local equivalents are limbs, explicit actions and refusal codes.
The wide helper initially used the reserved parameter name out. Renaming
it limbs resolved "expected parameter name; found `out`".

[observed] The first combined wasm32 build stopped with
"stack frame size (262208) exceeds limit (65536) in 'laser_test_pixels'".
The 256 by 256 RGBA oracle alone holds 262144 bytes. The runner supplies
`--wasm-ld-arg=-zstack-size=4194304` for the auxiliary Wasm suites.
All 179 selected Wasm cases passed in Node. The two large record suites
run on the native and Pilot arms. The host harness is native only.

## Repository gate

[observed] Three runs of `npm run check` hit the shared 60-second wall
clock limit on this host. The last run reported the following output
with tool paths shortened.

```text
caps tests: spawnSync node ETIMEDOUT
issues: spawnSync node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.09s.
```

All four commands from scripts/check.mjs passed separately. The budget
scan inspected seven categories, the caps suite passed 22/22, the issue
format passed and ref-check reported 337 LLP documents, 2307 references,
zero errors and zero unchecked. No timeout or gate was changed.
