# Android session study under LLP 0042

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15

## Loader cursor

[observed] The original loop in android/hybrid/src/core_engine.rs
uses sixteen rounds, followed on progress by a final fenced pump.
The normal application build selects local calls and never compiles
this body. oracle/setup.py copies the original loop into a provider
double. oracle/pump.rs emits ordered operations for zero through
sixteen productive rounds with verdicts, fences, both, alternating
replies and no carrier. The 65 distinct schedules in oracle/vectors.txt
matched all three K builds. The K protocol test covers the additional
retirement operation, cancellation and stale replies. The session
retains an eight-word header (64 bytes), the driver supplies 32 bytes
to begin and 56 to resume. No K heap allocation occurs. Rust retains
the engine, loader, carrier and their allocations. No borrowed pointer
survives a call.

[observed] In oracle/pump_bench.tsv, nine rotating triples of 34,000
schedules after warm-up used the same no-inline stock body and provider
doubles, a reused 50-byte trace and an order-sensitive checksum.
Median times were 1.22 ms for Rust and 8.61 ms for the K driver.
Paired K/Rust median 7.04, range 0.91 to 23.35. Repeat Rust/Rust
median 1.01, range 0.14 to 4.39. These are descriptive ranges on
a busy host. The stock loop has no reply validation. K includes
that extra check and the final forget request with a no-op host.
The difference cannot be attributed to K arithmetic alone.

[inferred] Preserve the state machine for the experiment. Compare
a batched synchronous fence and pump against separate requests once
the engine provider can own both in K. Any batching must preserve
cancellation, auth changes and the final pump. No syntax change
is justified by this result. The explicit mutable prefix form works.
See LLP 0041#parallel-handoff and LLP 0041.004#why-reopen-this.
The brief excludes reviewers. Astra 6.3, Fable and Neon seats
remain open. This assessment is the author's alone.

## First live adapter

[observed] The local-call selection ran 129 positive tests with three
ignored. The capture adds one generated test. All eleven bypass attempts
failed their named tests. In separate carrier-only and carrier-disabled
runs, stock and installed passed five and two tests respectively. The
first disabled run still used the original unlinked check. Only the
carrier-only run replaces the bounded Rust loop directly.
A first mechanical sample accepted four pump edits in 40. The missing
boundaries were the exhausted ticket space and malformed completion
fields. The revised test refused all 40, including all four original
edits. The input tie edit is documented in mutation-survivors.tsv.

[observed] The target loan uses 16 u32 and nine u64 words (136 bytes).
The K predicate borrows both and allocates no heap storage. The native
run in oracle/bench.tsv rotates Rust, K on prepacked words and K with
the live snapshot conversion. Cargo optimizes exact-android alone in
this test profile. The external scene dependency can remain unoptimized.
This is a boundary diagnostic and cannot establish shipping parity.

## Boot and retained state

[observed] The boot loan carries the provider feature predicates,
binding words and module packages. ah_core_engine_boot checks feature
bits 0 through 6 before colour, then native views, then local packages.
This order matters for the first public error. ah_lib_boot_with_kept_and_ibc
uses the admitted carrier, inset and kept facts. The first rejected
provider operation ends the sequence. Rust still formats engine
errors, holds the platform callback and owns construction and drop.
The old provider functions for platform refusals are absent from the
scratch adapter. The unlinked carrier cases use the stock refusal
body with a doubled plan query. The loader benchmark and its doubles
are independent of these extra cases.

[observed] The root, generation, children, quiet and scroll stores
now use the shared row directory. The directory takes 1 + 2n words
for n live IDs plus a packed word bank. Scroll rows have zero width,
generations one and quiet pairs two. The popped list uses a u32 count
and u64 entries. On short capacity the shim grows to K's requested
length and retries. The owner publishes a prefix only on success.
Empty child lists and duplicate visits remain representable. The
integrated test validates the visible deltas. Private tests check
insufficient space and unchanged publication. The allocator and
the typed scene object remain host resources. Copying suffixes on
insertion or removal can be linear. There is no measured parity claim
for this change.

[observed] The larger replay includes 399 vectors. The first boot
sweep accepted the following edits.

```text
session/boot.lsrk:55  < -> <=   if x.len<5: return AH_SE_SHORT
session/boot.lsrk:64  (x[0]&256)==0 -> true
session/boot.lsrk:68  < -> <=   if end<start or end>packages.len
```

[observed] The new package boundary test passes an exact five-word
header, an empty name and a five-byte prefix. It supplies an unusable
package loan when local calls are linked. The latter distinguishes
skipping the scan from running it and suppressing its final refusal.

[inferred] The fixed-width header and caller-supplied word banks are
adequate for this API. No language change or sub-RFC is proposed.
Cross-file calls use the frozen type declarations. The private scene
helpers and the parent release recipe still require one joined body.
The vendored scene reader and the core-link predicates are unchanged.
The package-prefix scan and feature ordering are local Android logic.
The K loader, text and flight work already published by the other
groups is used through their release manifests and adapters.

## Measurement limits and authoring friction

[observed] Across the nine pairs of 200,000 live hits, median elapsed
time was 7.08 ms for Rust, 6.88 ms with the complete target loan and
0.98 ms with a prepared loan. The paired loan/Rust median was 0.975
and the range was 0.931 to 1.159. The prepared/Rust median was 0.138.
The latter leaves out the dominant cost of extracting a row. These
data cover one live button and exclude the rest of a frame. The
seeded million-case check in oracle/native.rs varies node identity,
generation, revision and submit on a captured snapshot.

[observed] A short writable prefix written as
`h.as_mut_slice().take(7)` failed with LSR0105. `take_mut(7)`
keeps the write permission. A direct declaration of `extern fn
engine_run() -> u32` failed with `expected fn or pub fn`. In this
lane the request and completion interface also makes ticket misuse
and stale replies testable without a VM. The scratch adapter drives
the effects synchronously. A live cancellation from Android has not
been measured.

[inferred] Keep shipping Rust. Both the noisy target result and the
cost of the synchronous pump need a comparison at frame level with
equivalent provider work and optimized dependencies. Logical buffer
sizes do not establish peak device memory use.

[observed] The repeat sweep refused all 40 boot edits and all 40
pump edits. On input it refused 39. The only survivor changes which
of two equal timestamps is returned. The proof is in
mutation-survivors.tsv. The sweep hashes the release, replay, driver
and compiler selection in oracle/mutation-key.json. Repeat with
`./check.sh sweep`. A regular check also exercises the 26 directed
edits using the three-build runner and requires a named test failure.

## Joined release

[observed] On compiler 3214567e and Exact3 fa6a2bcc with rustc
1.100.1, 2,102 captured operations reduced to 399 distinct vectors.
Twelve tests passed on all three K builds. Wasm replayed every
vector. The standalone release approved 211 Lean sites with 154
residual checks per target. The joined release approved 1,138 with
906 residual per target. The larger graph includes the effects, text
and flight releases. All 26 directed edits and all 16 live bypasses
triggered test failures. See evidence.json for the commands, selected
test names, source hashes and compiler identity.

[observed] The expanded standalone adapter passed 129 tests with three
ignored. Stock and installed passed the same five Ibex tests, two
plain tests and one image-disabled Shop test under their respective
feature selections. The plain variant now routes the refusal through
K. The full hostless crate passed 178 tests in both the stock and
joined packages with 12 ignored on each side. The sorted lists of
passing names matched. The three assigned tests remained byte-identical
to their pinned originals. The twelve ignored cases span Android
device and JVM checks outside the session assignment.

[inferred] The unmodified Cargo suites establish behavior at the
installed call sites. They cannot demonstrate a K replacement for
every source inspection, device check, plan decoder or engine
operation. The Rust capture shares projections with the adapter.
A missing field in that projection could affect both. The unmodified
suite and targeted bypasses provide a second check on visible
behavior. See the lead's NEEDS.md for the provider contracts.

[observed] A separate run of the Tier 2 comparison in
oracle/matrix.py enabled tier2-text and exact_tier2_text throughout
the dependency graph. The four joined K input modules in scratch
and group.wasm were byte-identical to those from the full suite.
Stock and installed runs passed the same 30 cases (17 apps, five
Ibex and eight session) with none ignored. The Shop case rendered
glyph lines via a mock Android bridge. It leaves device shaping and
real VM handles untested. The default check now includes this
comparison after the hostless suite.

## Update 7 baseline and test boundary

[observed] The local integration branch and compiler were unchanged.
The pre-edit ./check.sh rerun on 3214567e regenerated the entire
receipt byte for byte, including the 30 Tier 2 cases. The source
inspection at apps.rs line 1121 reads Kotlin at compile time. The
minimal probe in repro/apps.lsrk reports LSR0102 for include_str.
The Rust tests remain untouched. The source-only case has no session
input and does not qualify for a replayed test row.
