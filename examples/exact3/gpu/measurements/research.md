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
200000 calls. Median time was 377458 ns Rust and 623250 ns K, with
2096 KiB peak RSS each. K includes a library call. Rust can inline and
remove temporary vectors. This shared-machine sample measures neither
the full parser nor adoption parity.

[observed] An early adapter truncated manually constructed Work values to
the record domain. The final ABI splits both u128 values into high and low
words. Four base-2^32 limbs suffice for the scaled low product, and the
carry selects checked overflow. The 42 wide vectors include checked and
wrapping modes, ties, a zero denominator and the top of the u128 range.
The driver follows overflow-checks explicitly. It runs both choices with
debug assertions set to the opposite value. The compact formatter
handles twice-medians below 2^65. All 84 half values are compared with
Work::medians at the exact required size and with a byte missing. The
boundary pair is 2^65 minus one and 2^65.
A committed Unicode transition table represents the pinned standard
library's string Debug escape set. The check regenerates this property for
every scalar. The K formatter performs the escaping itself.

[observed] gm_readings returns a status and the first failed byte span.
The new gm_admit entry replays that line in Rust evaluation order. For
example, an unqualified load can win over an unknown mode, and number
parsing precedes a triple length error. Thirty Rust-generated panic
payloads include unwrapped parse failures, range errors, abbreviated
scientific notation, signed zero, bounds, duplicates and invalid bars.
The adapter forwards the payload. K also projects the Vulkan pairs,
combines three reports, computes work and filters threshold batches.

[observed] A second generator calls the six public record functions in
both trees. It compares panic strings, arrays and named report sections
separately, preserving the bits of every returned time. The primary run
uses a million generated records, twelve boundary cases and six long inputs
per entry. The generator selects from a 64-way template dispatch. Its byte
mutation pass checks UTF-8 acceptance against str::from_utf8. The three
float arguments take all combinations of a ten-value domain that includes
both zeros, the least subnormal, both infinities, NaN and f64::MAX.
The secondary run reverses the overflow and debug settings. Evidence
arguments with embedded line breaks run directly through row and work.

## Recordings and host requests

[observed] The two builds use separate joins. The admission and manifest
helpers would otherwise collide. The second join vendors the existing GPU
device schema, lifecycle, shader and wire helpers, web fixture frame builder,
manifest reader and record codecs, and base snapshot 007. K constructs
recordings directly, packs the two sets of fixed registration fields and
places the caller digest. The ABI moves opaque compiler and library fields
without concatenating them into a u32 buffer. The Rust test workspace
exposes the manifest library's private structural reader and writer for
marshalling. The public validating loader would reject intentionally
unsealed constructor inputs. Neither registration calls a bake.

[observed] K issues submissions, polls, sleeps and yields. It checks replies,
keeps the ready set as 24 bits, selects the last successful read by token,
counts exact RGBA values and chooses the timeout boundary. The host owns
device resources, byte buffers, actual clocks and sleeping. The portable
tests supply clock values directly. The native host compares panic versus
success, poll and submit counts, encoded frame hashes and final bytes. It
compares arithmetic panic strings and serial values after a caught unwind.
It compares full device panic strings and leaves wall times free.
The original trace check did not distinguish a wrong submission from
a fault on the same reply. Readback checks submission first. The first
frame checks device errors first. Five paired cases now compare the
message for colliding errors in both arithmetic modes. The pixel
checker returns the actual count for the first failed assertion. Sorting
uses a local heap over total-order bit keys on a single page. With multiple
pages K counts successive bytes of the ordered keys to recover both middle
ranks, including signed zeros. The native tests compare 4095, 4096, 4097,
8192, 8193 and 65537 samples with Rust, and split two reads across an
8193-command frame. Arithmetic NaNs are compared by class.

[observed] gm_wire_page uses the same acyclic device type metadata as
gd_decode. It carries scalars, lengths and UTF-8 across pages, checks
the checksum and accumulates reads. The wire harness sends each mutated
frame to both decoders and pristine Rust. A separate K vector splits the
full quad recording at every byte. The large vector guard accepts a
4294967297-byte declared payload with enough remaining space, then
rejects that length with one byte too little. This tests the length
arithmetic without allocating a four-gigabyte buffer.

[observed] The separate bake_measurements example stops in unmodified Rust
at painter/examples/bake_measurements.rs:56:5 with
"assertion `left == right` failed: painter fixture registration must match the bake".
The registration says Texture where the bake says TextureUnfilterable.
The pinned registration remains the constructor oracle. The GPU tests
themselves pass with four upstream ignores in bars.

## Evidence and limits before the independent review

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
read counts. For refusals, the K status codes agree and the device
schema supplies the same error string as Rust. A truncated four-byte
header field now wins over a mismatching byte inside that field. A
bad checksum still wins over both. No platform transcendental
functions were needed.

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
the refusal. Both controls now fail for the seeded changes. The disposable judge
adapter discards the compact finding list as an additional negative control.

[observed] Each public adapter entry has an independent stock substitution
build. The harness checks ordinary equality, then perturbs a K result or
supplies an alternative valid K recording and requires a changed result.
For pure functions the mutant can call through to K and discard its answer.
For stateful entries it returns through stock directly, avoiding duplicate
device calls. The control checks compile status separately from refusal.
Each of the two manifest modules gets its own build.

[observed] The Update 7 sweep covered admit, pages, evidence, sessions,
chunks and wire_pages. An initial changed conjunction in the debug formatter survived
until the oracle supplied multi-digit scientific mantissas. An exact-size
page loan caught the strict capacity mutation. The initial logs were kept.
Seventeen of 18 final samples in those files were refused. The one
survivor stores an unchanged minimum on equality. Archived samples
are identified by pin and input hashes, separately from fixed controls.

[observed] The pre-audit review changed sessions, wire_pages and wide.
The shared session tests also changed the mutation input for recordings,
pipelines and manifests. The six new samples in oracle/kmutate-audit.tsv
refused 17 of 18 faults. The redundant manifest validation survived again.
The other nine executable files retain their recorded samples. The two
constant-only files are types.lsrk and unicode.lsrk. Across the latest
sample for each of 15 executable files there are 39 refusals, three
equivalences and three historical misses. The load, capacity and verdict
regressions remain in the fixed suite. A stale source digest now marks
a sample stale without rejecting the program on that basis.

[observed] The 495 three-build cases comprise 74 threshold cases, 134
frame results, 134 report groups, 42 wide-count cases, 10 boundary tests,
27 fixture cases, ten session cases, 37 API and boundary cases and
20 scripted traces and seven device paging cases.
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
All 227 selected Wasm cases passed in Node. The two large record suites
run on the native and Pilot arms. The host harness is native only.

## Earlier clean archive verification

[observed] A full `git archive HEAD` at `5826aa872cb7c918316ea56a626b5197f0e3a69d`
was extracted to an empty scratch directory. A standalone build ran
with RUST_TREE unset. The comparison then used the pinned reference,
a new Cargo target and a new compiler cache on macOS arm64. Linux
x86-64 was unavailable. Metal bars and no_translator are gated by
macOS in the original source. Linux records both and the three dependent
examples as skipped. The admission suites and portable Painter tests
remain enabled.

[observed] The archive contained 68741 regular files. Before and after
the two commands, the SHA-256 over sorted relative paths, file modes,
symlink targets and regular file digests was
`fa21ad0e15cd88bba4c9ab7a00cc7600bf137df66070e9033060ed83e29284b0`.
The driver wrote its result under the build directory. The reviewed
snapshot was copied into this port separately. That run established the pre-audit baseline.

## Earlier repository gate

[observed] Four earlier runs exceeded the shared 60-second limit.
Two pre-audit attempts passed budgets, caps tests and issue format, then
timed out at reference checking. The second reported

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```

All four commands from scripts/check.mjs passed separately. The budget
scan inspected seven categories, the caps suite passed 22/22, the issue
format passed and ref-check reported 337 LLP documents, 2371 references,
zero errors and zero unchecked. The final combined run passed all four
checks in 33.67 seconds. No timeout or gate was changed.

## Independent review and response

[observed] The reviewer found identical answers on 114 extra edge
records. M2 and M8 survived because equality at the launch tolerance
and the largest finite parsed submission had no dedicated witnesses.
The review also identified an old nonfinite-load survivor and a cache
key that omitted flags. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) maps
the new tests to the findings. The generated comparison now includes
1,000,018 cases per API with checks and 32,786 with wrapping. The
checked readings, work and launches each refused 93,609 inputs.
Each checked report refused 109,234. The wrapping counts are 3,110
and 3,622. Each result or panic payload was compared with Rust.

[observed] The former adapter appended length-prefixed rows. Its memory
and offset needs grew with the entire accepted log. Now K stores the
process and set records across calls and names the original bytes it
may need again. The 28 possible slots cover a stray row, three errors,
three core lists, three counter reasons and six each for set errors,
held reasons and counted reasons. A new row can fill only the first
needed slot. The direct row API preserves embedded newlines. A second
driver scans full records for LF and accounts for a preceding CR even
when the two bytes arrive in separate windows. A 64 KiB prefix forced
all 134 records down this path under both overflow policies.

[observed] With a single reused 64 KiB row the stock and adapted
evidence states agreed across 4 GiB of recognized input. A separate
decimal continuation passed 4,295,032,859 bytes in parts. For a direct
cross-check, oracle/large.rs also allocated one full-size string and
reused its storage for the second case. Both stock and adapted launches
returned submission 1.0000001 and no whole span at 4,294,967,323 bytes.
All six work slots matched at 4,294,967,387 bytes, including the messages
before and after the long free block. This extra test is opt-in because
of the allocation. The remaining limits on a single irreducible row and
output spans are in BLOCKERS.md.

[observed] The response check used a fresh archive of
`examples/exact3/base` and `examples/exact3/gpu/measurements` at
`e94097cbf19757769fa50e01540d1953853e6efd` on macOS arm64. The initial
build had RUST_TREE unset. The full comparison used the pinned reference
with new Cargo and Laser caches. The 522-file archive had the same
path, mode, symlink and content digest before and after both commands,
`5d743ec35ffb10fe0ccfd0e8185764597810d3dc027bce14f33fc0508dfaed55`.
Each of three K arms passed 518 tests, including the 24 boundary and
nine stream tests. All 250 selected Wasm tests passed. Lean approved
1116 of 1708 sites in the judge and 735 of 1193 in the fixtures.

[observed] The full comparison refused 57 fixed mutations, 28 Rust
substitutions and the extra direct bypass of admission.medians. In a
separate integrity test, changing one historical status from SURVIVED
to refused without changing its checksum was detected. A different
compiler pin marked all 16 samples stale. The repository gate passed
in 27.99 seconds with 22 caps tests and 2475 references.
