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

## Session stores and numeric projection

[observed] The live adapter replaced four Rust BTreeSet fields and
the test identifier HashMap. The sets share AhNodeSet. K locates the
rank, shifts the suffix and publishes a count, or asks for space before
any edit. Two consumed-prefix lengths form a merge cursor. A union
returns each common ID once. A symmetric difference skips it. An
empty left prefix with no spare word exposed a surviving non-strict
comparison at sets.lsrk line 53. The new boundary test rejected that
edit. The second sample of input.lsrk also reached a previously
unsampled receiver gate. Testing all four native and view pairs
rejected the change from and to or. No timestamp equivalence appears
in the current sample. The historical tie argument remains valid.

[observed] The label table stores two header words, 1 + 2n directory
words, 2n location words and the UTF-8 byte payload. A new draft is
published only after the engine returns a refreshed cursor. A later
name for a repeated ID selects the new location. Earlier bytes expire
with the draft. The K lookup returns the byte interval. The adapter
borrows str and supplies initialized storage on request. The Rust
test harness can enumerate the directory without a second map.

[observed] The original f64_to_f32 path discarded the sign of
0xfff8000000000001. See repro/quiet.lsrk and the first mismatch in
BLOCKERS.md. K now preserves the sign and upper payload and sets
the quiet bit before float materialization. The native reference
uses Rust casts on black-box inputs. The focused corpus crosses
twelve bit patterns in both positions. These include both zeros,
subnormals, infinities, ordinary finite values and several NaNs.
This operation is a cast. No platform min or max is involved.

[inferred] The new membership bank needs 4 + 4n bytes at capacity n
and a merge borrows eight bytes of cursor state. Insertion remains
linear. A full ordered pass transfers one item per boundary call.
Comparison with a tree therefore needs to include updates and traversal.
No performance parity is implied.

### Shared providers in the session

[observed] The session manifest includes each published API for
lib.rs. The combined builder deduplicates the same source contributed
by several groups. The four standalone membership fields use distinct
AhNodeSet banks. A scan over one bank merges it with itself, yielding
each key once. The aggregate uses the directories that delta installs
before session. Inspection of the disposable Session confirmed that
the typed provider fields replace the Rust maps, sets and frame.
The session carries the backing allocations until destruction.

[observed] The 35 top-level JNI conditions on the raw handle moved to
ah_handle_dispatch. Its five modes cover simple access, flight
identity, nonnegative codes, required values and pairs. Rust retains
the pointer operation. Hostless tests exercise the predicate with
opaque bits and compile the JNI callers. They cannot establish VM
lifetime or thread affinity.

[observed] oracle/seams.py links the lead's seeded Rust comparisons
against the actual joined library. Each export used by those models
has a skip control returning the type default and a separate control
altering the native result. The initial low-bit change to a retained
row's size request made the model retry with insufficient space.
That timed out at 30 seconds. The replacement keeps the request intact
and flips only the final changed flag. No timeout counts as rejection.
Standalone controls separately check for missing dispatch even when
a Rust expression returns the expected scalar on a fixed input.
Neither form of synthetic control proves a host ran a particular
call. The matrix records exports observed on named Rust test threads
separately. Per-export counts are counts of distinct passing names.

[observed] oracle/store_bench.tsv records nine paired runs of the
same seeded 200,000 edits and lookups on a 256-ID domain. Each arm
also scans the ordered set every 64 operations and must produce the
same digest. The Rust arm uses the shipping BTreeSet operations.
The K arm includes the backing allocation, growth and item-by-item
ABI traversal. Both run at rustc -O with the release archive. The
median K/Rust ratio was 0.655, range 0.457–1.432, with second through
eighth order statistics 0.594–1.013. This shared machine was also
building tests. The bank needs at most 1,028 initialized bytes at
this key limit plus the Vec header, spare allocation and an eight-byte
merge cursor. The trial did not measure Rust tree allocations, RSS
or a shipping Android frame. The dispersion and missing integrated
frame comparison leave parity open. Retain Rust.

### The engine measurement boundary

[observed] The stock entry to core_engine::boot already receives
Box<dyn StyledPlatform> constructed by the caller. Installing the
text group's CachedMeasure at that point gives the engine a K-backed
cache. In the aggregate, the text installer ran first. Installing
the same adapter twice would discard the first cache and break
reentrancy. Session verifies the presence of both dispatches in the
existing implementation and leaves it intact.

[observed] The standalone check imports the shared paragraph API,
the text group's measurement and cache sources and the integral
rounding dependency. The run-count selector shares a module with
Tier 2 error formatting. The first trial reported unknown K function
ah_text_member_copy. Including the provider's tier2_text module
resolved that dependency. No sibling file changed.

[observed] The fixed measurement comparison covered a million
generated requests and the same number of UTF-8 suffix variations.
500,224 suffix cases were valid and 499,776 invalid. The key
comparison used the real Rust MeasureKey built for each of a million
styled requests. oracle/paragraph.py forwards those keys to the
provider's comparison in the capture build. In the installed build
the provider allocates a six-word per-call header and passes the
post-callback byte end to the K continuation. A reentrant measurement
can advance that byte end. The cache uses 40,964 u32 words at
first use plus key bytes, separately from the 24-byte continuation
and 12-byte metric result. The engine still retains its platform
object, the layout provider and any Android VM reference.

[observed] The unmodified core-engine types file at
vendor/engine/core-engine/types.lsrk declares a key for the
platform and another for the window. These are useful identities.
They supply neither an Android platform callback nor the lifetime
of the engine behind the window. The current carrier uses the host
provider for those services. No standalone K engine claim follows
from the paragraph differential.

[observed] The joined paragraph model produced 332,937 hits and
667,063 misses in a million trials. It exercised 133,661 stale replies
and 146,832 failures. The controls skipped start and continue, then
altered each answer independently. The isolated tests also refused
each continuation phase when selected individually. The signed-zero
min and max cases and one million non-NaN ceilf comparisons used the
provider's round.rs and the libm rlib selected by Cargo. The largest
platform delta was zero ULP on this host.

### Session packaging tests

[observed] All eight tests in tests/session.rs passed in the Tier 2
comparison. Three examine the APK command, build script or generated
host classes. Those named threads had no recorded session dispatch.
The build script tests execute /bin/sh at lines 441, 493 and 594 in
the pin. The fixture repro/session_build.lsrk describes the missing
host operation. The original tests must still inspect the actual
APK inputs. This row remains partial.

### Ibex sibling-window test

[observed] The five carrier-enabled tests include a sibling-window
case that drives two CoreEngine instances directly. It made no
observed call into the measured session exports. The provider's
ce_sync_auth_fence compares input epochs. The caller still has to
get the current epoch from the app behind a window key. The fixture
repro/ibex_auth.lsrk uses the real CeEngine declaration to show the
boundary. The stub-isolation test separately boots a session and
reads Kotlin and shell files. Only the boot reaches this port.
