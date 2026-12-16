# Swift generation in K

**Type:** Research
**Status:** Experimental
**Systems:** Language, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15

The scope is seven rows under LLP 0042, following LLP 0041#parallel-handoff
and LLP 0041.004#conversions. The borrowed writer follows LLP 0037's
direct output comparison. Neither a completed proof nor a length match
establishes the content or order of emitted Swift.

## Timing rule

Compare all 32 catalogue choices in repeated batches with optimized Rust
and optimized native K on this host. Alternate order, retain paired times,
measure repeated Rust as a noise control, verify output before timing and
record returned capacities as a lower bound on retained buffer memory. Report a median paired ratio and bootstrap interval.
Treat overlap with 1 as unresolved. The section and integrated cost both
need evidence before any adoption. Keep Rust in place.

## Catalogue

[observed] The standalone pinned function and K agreed on all 32 inputs,
including a one-byte-short retry request. K writes parts through an
exclusive loan. The benchmark includes constructing, validating and
dropping the returned String. In [21 pairs](oracle/pairs.csv) K/Rust
was 0.825 (95% paired median bootstrap 0.758–0.889, seed 10), repeated
Rust/Rust 1.026 (0.968–1.080). The sum of returned capacities for 32
choices was 1024 bytes for the K adapter and 677 for Rust. This excludes
allocator overhead and temporary buffers. No integrated parity claim.
The simple wide counter works without a language change.

## Archive and source selection

[observed] The build uses base snapshot 007 unchanged for UTF-8, numeric
decoding, JSON events, decoded keys and the controls cursor. K reads
environment before the manifest, declines incompatible worker handles
before either read, and serializes paths as length-delimited OS bytes.
Only display paths undergo lossy conversion. SDUI requests the first
matching archive. The session builder needs the last match. The local
core artifact reader implements the latter until core lands.

The command and output windows live with the parent. Wide counters
separate required capacity from the u32 indices. Short buffers can hold
private partial bytes. Callers discard them. The spelling of grouped
edit parameters cost a rebuild. Prefer explicit modes on each parameter.

## Composite emission

[observed] The K writer imports three frozen layouts and joins the
controls, seed, world and native module pump writers. It uses a
private candidate and stops at the first provider refusal. A retry
starts at zero. No OS effect occurs inside a writer. The window
session, viewport, owner and app fragments are separate inputs.
Local Swift fragments cover scroll base selection, image callbacks,
symbol ink from scene/images, automation files, account delivery,
motion, switch, slider and search defaults pending provider exports.
No cross-group provider internals are counted here.

The pinned crate passed 54 filtered tests and the linked copy passed
the same 54. The first 284 vector run included 92 full hook records
and nine host-only records. Another 194 cases covered requests and
replies. Eight boundary cases brought the native and Wasm totals to
486. The Swift link test refused ApplierApply.swift with bindLinkMenu
missing. The unmodified reference later reproduced that failure.

[Inferred] Fixed argument order and one-byte flag loans avoid an ABI
dependency on Rust struct padding. Inlining the long Swift strings
makes review hard. Keep their source fragments local until a provider
publishes an exact writer. No language change proposed.

## Checks after integration

[observed] The lead graph assembled 513 paths from 15 landed groups,
with exactly one at_swift_hooks_emit and no repeated declaration names.
The production group built to a 436,696-byte native archive. Lean approved
1,445 of 1,952 sites. The 507 residual sites retain checks. On the
Wasm survey Lean approved 2,534 sites with 510 residual. The survey
module includes the expected bytes and is 2,871,631 bytes.

The public Rust example calls the unchanged crate. For private calls
the scratch harness instruments only the test callers and adds a
capture helper. The capture run passed 46 tests including that helper.
The separate command oracle compiles the private functions verbatim
against the pinned dependencies. Its process double records argv and
environment and returns controlled replies. No live Apple SDUI archive
was built by this double. The 478 comparisons break down as follows.

| Inputs | Count |
| --- | ---: |
| Catalogue flags | 32 |
| Full, host, image and list outputs | 104 |
| Launch combinations, raster fragments, headers and sessions | 64 |
| Optional archive args | 84 |
| Worker, raster override and environment | 105 |
| Bridge and attachment cases | 26 |
| SDUI and core commands, statuses and replies | 63 |

Ten private probes cover exact capacity, invalid loans, early refusal,
field combinations, invalid stages and publication. All 488 passed
native O3, native ASan and UBSan, Pilot and the Node Wasm runner.
The hook generator uses seed 0x7f31ab83 and the edge generator uses
17. Expected outputs include every byte and the order of all frames.

## Integration controls

[observed] The stock and linked copies each passed 54 focused library
tests. This filter includes provider tests and does not count as 54
calls to K. The linked exact-macos library passed 13 with one ignored.
The original host simulator and link tests failed in both copies.
The two source lists omit LinkMenu.swift. ApplierApply.swift calls
bindLinkMenu at lines 751 and 984. No device was requested. The
unmodified runtime fixture passed once per build. It exercises only
the shelf and painter in Swift and contributes no K result.

The source budget also failed in the reference, 23,066 lines against
23,000. The first linked library run had 422 passes, two failures, 43
ignored and one filtered. Its second failure was a prebuilt-cache lock
timeout. The stock isolated case passed and the linked retry passed.
The final linked library run passed 423, failed only the Swift budget,
ignored 43 and filtered one. The group check exited 1.
The PID 1 signal test remains excluded by the lane fence.

[Inferred] Neither compiling the Swift with additional sources nor
increasing the budget would demonstrate parity with the original tests.
Both reference problems need upstream fixes. Some Swift hook tests
read static sources or other providers without entering the generator.
These stay partial. The whole group remains below integrated status.

## Faults and limits

[observed] The first partial sweep exposed a redundant pending reset and
missed probes for an invalid header, a trailing unrelated flag, raw
paths, invalid archive labels and an exact-fit text loan. Removed the
redundant reset and added the missing cases. The next sweep left eight
survivors. Provider UTF-8, first refusal, single acceptance flags,
delivery and the independent field and wake branches now cover seven.
The remaining audit change is equivalent with marks disabled. Both
audit values occur in the 32 launch combinations. See the per-file
[reports](oracle/mutations.json) and [explanation](mutation-survivors.tsv).
Line numbers refer to the stripped joined unit, excluding the two
leading import and blank lines of hooks.lsrk. The sample of ten faults
per file does not exhaust the possible changes. It tests Wasm replays.
The full unmodified graph also runs through the three native arms.

[observed] The controls length calculation changed across the merge.
The new build retained 1,445 approvals. The compiler team's per-file
rule keeps the first sweep result with its pin where the unit and
probes are unchanged. Composite, host, features and hooks reran after
the last four private probes. The extra tests leave the Rust answers
unchanged. The joined graph uses a single frozen types.lsrk identity.

[Inferred] The catalogue result cannot establish the cost of a full
build. The adapter retries from zero on short space and copies each
provider fragment into the candidate. Try an initial capacity based on
a prior successful build and measure whole-product time and peak memory
before adopting any path. Keep Rust as the shipping implementation.
