# Plan texts research under LLP 0042

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Language, Interop  
**Author:** Codex  
**Date:** 2026-12-15

## Hour cycle

[observed] Eight differential inputs and one killed mutation exercised the
extension scanner. The first run approved 13 of 25 sites. Rust and K
both borrow input and return scalars or static words with zero heap
bytes per lookup. See bench.csv for 15 alternating pairs of 250,000
lookups and a second Rust timing. The first run's medians were about
1.53 ms Rust and 1.19 ms K. Rust split and normalized the result to a
code. K returned that code directly. The difference includes the ABI
and this representation choice. No claim of integrated parity.

[inferred] Keep explicit bounds and byte scanning. No language change
is needed for this slice. The lane brief excludes other reviewers.
The Astra, Fable and Neon seats remain open.

## Strings

[observed] The 290-vector run found a dynamic needle lowering defect
even where the native, sanitized and Pilot answers agreed. See BLOCKERS.md.
An explicit bounded comparison fixed the disagreement. Nine mutations
failed tests. A borrowed PlanText stores two u32s and a flag. A fill
keeps one descriptor per resolved piece before allocating output.
Rust holds two machine words per piece. The initial adapter recopied input and
repeated scans. The audit follow-up below replaces that protocol. Hour lookup timings cannot establish
interpolation or whole-plan performance. Retain shipping Rust.

[inferred] Prefer the library comparison while eq_at is investigated.
Binding a scalar loop limit and splitting expression parsing made the
proof obligations tractable without changing the message grammar.

## Message compilation and auditing

[observed] The next run matched 699 vectors in total with 20 rejected
mutations. Tests compare the ordered compiled representation independently
of evaluation, including literal versus numeric equality and invalid keys.
An audit keeps base sets by offset and length and reuses the entry search.
It emits the fields of PlanCatalogIssue directly into a private writer.
The compiler stores borrowed pattern spans instead of cloned strings
and exports complete variants at the boundary. Repeated key lookup is
linear in prior arms and sorting distinct names can take quadratic work.
The adapter also moves bytes for each host call. These costs remain open.

[inferred] Keep the base integer parser and a single scanner. The plain
integer record import cannot pass PlanCompiledMessage or its arena. No
new language proposal beyond the existing record-import work is needed.

## Product records

[observed] The first combined run matched 833 vectors including 134
surface cases. An additional examination of the linked executable found
the marker at byte 301355. The initial K literal omitted the first zero
but acquired one from its surroundings. Split the suffix in two and
test the scanner against its own binary. Keep the public marker for
callers deliberately declaring records. The declaration list stores
offsets rather than copying every field during parsing. Duplicate
comparison is byte-exact and a matching duplicate pops its scratch fields.
The sorted index can move many records on insertion. There is no measured
speed advantage over Rust's BTreeMap for this path.

[observed] A direct call through the native ABI failed with Rust E0015.
The alternative of dispatching by evaluation context required an unstable
intrinsic. Instead, requests.lsrk implements a request and completion
protocol in scalar K. The native writer uses it with arenas. The Rust
adapter uses the pinned compiler's Wasm instructions. At each step the
caller lends a byte span. K selects its source, checks capacity and
computes the next position. At completion K requires exact length.
One size query consumes the same sequence with no output array.
The Rust adapter can therefore expose both generic const constructors
without knowing any field names or final sizes at build time.

[observed] The interpreter has no plan operations. It executes the
compiler's integer instructions, control transfers, immutable data loads
and ABI result store. It consumes 16 u64 locals and 16 u64 operand slots
(256 bytes together before optimization), plus the result, parameters
and cursors. Unsupported compiler output is a build failure. One more
scalar export projects a slice of the category vocabulary, restoring
const use of PluralCategory::as_str. K returns a slot index for a
borrow of Undeclared.surface, including when both strings compare equal.

[inferred] This bridges a narrow compiler boundary at substantial cost.
Keep it in the experiment. Future work could evaluate generation of
const Rust bindings from verified scalar exports. No compiler changes
are part of this lane.

## Measured costs

[observed] The repeated optimized run on Apple Arm64 used 15 pairs per
probe. Change is K time divided by the corresponding Rust time minus
one. The interval is the middle half of the pairs. The control is the
median change for a second Rust run. See [lookup](bench.csv) and
[conversion and recording](cost.csv), with operation numbers from README.
Probe 119 calls the const-compatible Wasm adapter on dynamic inputs.
The time is for 250,000 lookups or 20,000 calls for each other probe.

| Probe | Rust median ms | K median ms | Change | Middle half | Control |
|---|---:|---:|---:|---:|---:|
| Hour cycle | 1.538 | 1.319 | −14.1% | −17.8 to −13.6% | +0.04% |
| Pseudo-localization (13) | 1.661 | 3.055 | +84.1% | +74.7 to +86.4% | +0.01% |
| Dice record, native (19) | 0.266 | 5.028 | +1758.4% | +1534.7 to +2095.0% | −0.06% |
| Dice record, const adapter (119) | 0.266 | 13.216 | +4947.7% | +4491.3 to +5871.7% | −0.30% |

[observed] Rust reported a 32-byte string capacity and a 58-byte array.
K uses a 1,024-byte inline buffer per arena before spilling (generated
laser_rt.h, laser_arena_init). The two measured K results fit inline.
The driver also allocates a 64-byte result for pseudo-localization and
uses a 58-byte record array. The encoded input payloads take 22 and 38
bytes respectively, excluding Vec overhead and spare capacity. Each
native call constructs these inputs. Probe 119 borrows the fields
directly and uses a 58-byte result with the interpreter slots described
above. Storage figures exclude the process high-water mark. The machine
is shared and the samples include noise.

[inferred] The record path adds dynamic encoding, UTF-8 admission,
arena initialization and two copies to a fixed-size Rust operation.
The large loss warrants measuring a typed K caller separately.
The interpreted path removes input packing and adds per-span Wasm
dispatch. The Rust control and real run both use black-box inputs. The
lookup experiment does not establish parity for integrated messages or
plans. Retain Rust on all paths and leave optimization for the integrated
pass. No general language change is proposed. Dynamic eq_at was fixed in
compiler 378c10b8.
The explicit bounded comparison remains valid.

## Cost of the group split

[observed] The group followed the lead's source order and hash. The
initial checkout lacked pool, debug and schema accessors. A packed input
projection allowed locale and binding work to proceed without an alternate
decoder. The adapter must still marshal table slices, slot flags, ordering
and references. No Exact3 dependency beyond these views was needed.
We renamed the private string reader to avoid the schema group's
plan_texts_read name and reconciled method names against the lead's map.
A merge added debug and pool to the join and required a portable runner.
The lead runner referenced its own host path. This group's runner accepts
the external tree and tool environment.

[observed] The next merge changed reader to require base text before
its definition. The lead's records.py probed the frozen declarations
on dc92ac9b. The provider exports all 48 eligible records and the
consumer imports 24 used by this join, including PlanRange and PlanBytes.
The other 83 declarations include booleans or nested fields. Those,
the sums and functions using record parameters or arena edits still
require one consumer. The second build and replay are additional work
for the split. Every mutation recompiles the standalone join.

[observed] Base snapshot 002 handles byte comparison, scalar decoding,
search, integer parsing and decimal digits. Unicode White_Space,
control tests, sorted names and the ordered surface index are local.
No other Exact3 crate or external Rust library implements these
operations on the K side.

## Source audit

[observed] Before edits the joined source and static tests had 397
declarations with no duplicate or unresolved call. The one eq_at needle
was literal. There were no direct f32 literals, Slice[i64], exported
arenas or large Wasm arrays. The largest array even in the native join
was 480 bytes. oracle/silent.py repeats a conservative check before
building and replaying. The refusal test's sole fixed arena budget was
replaced by explicit limits and an exact-fit check. Test inputs include
the earlier failing dynamic hour-cycle comparison.

## Pre-review checks on 378c10b8

[observed] The first run of the previous suite passed on the new
compiler with Rust 1.100.1. SILENT-FINDINGS.md named no plan/texts
file. The only single-precision arithmetic here uses converted locals
in the vendored number module. Update 2 removed the need for the
archiver substitution. The combined join still requires the order
documented in README.md. The source gate checks for unresolved calls,
duplicates and risky forms before compiling.

[observed] The clean archive used f7c218a71 and separate scratch
directories. The release compiler reports "git unknown" in its ABI
headers. The runner therefore reads the companion commit file at
execution time and hashes the actual executable. It obtains the Rust
version by running rustc and checks the channel against the reference
toolchain file. K-only verification ran with RUST_TREE, the lane
variables and the reference pin unset. The runner takes no data from
Rust to construct K and emits logs, fixtures and results under TMPDIR.
SHA-256 manifests for all 726 plan files matched before and after
the three archive runs. Each row contained the digest, a space and
the relative path from texts. Sorted by path, the manifest itself
hashed to de7a766181a42024ffcbd1e7b56191c0390e14bf9edd3bc71db2e2f39cc4ca15.
Tests ran on macOS Arm64. A second Clang 22 Wasm build of the scalar
exports also decoded locally. No Linux host was available for a full
cross-platform rerun.

[observed] The pre-audit gate covered 1,487 vectors in 85 tests
on three arms and a second replay through each native ABI. Both linked
executables scanned their own bytes without finding a spurious marker.
The native build had 758 approved sites out of 1,165 and 407 residual
checks. Approval does not prove output equality. Wasm matched all
20 extension lookups. For 14,926 scalar inputs, Node's Wasm results
agreed with the Rust interpreter and both native libraries. Wasm
verification approved 11/25 scanner sites and 5/15 request sites.
The freestanding backend still lacks general arenas.

[observed] The initial 400 kmutate faults left 40 survivors. Several
turned an allocation failure into success. A new instrumented copy
of the emitted C visits all 93 group functions and refuses 23,903
individual pushes. Each trial requires an untouched destination,
PLAN_NONE and a successful retry after the failure sequence. The
same probe checks exact capacity. It supplements ordinary release
and sanitizer replay. Neither the runtime header nor the compiler
is patched. The probe fails closed if its expected push hooks change.

[observed] Additional cases cover invalid strings and impossible
counts, equality at a zero-byte completion, multiple validation errors,
empty and duplicate selectors, Unicode whitespace and the first error
for a malformed duplicate record. Equal argument names on distinct
surfaces must produce distinct findings. Equal ordinary translations
and changed accessibility labels must avoid the untranslated-label
diagnostic. The hour scanner now checks the end inside the delimiter
loop before indexing. This avoids a second end condition and keeps
the increment bounded even on the largest admissible slice.

[observed] The first integration attempt during the initial port failed
with E0463, "can't find crate for exact_plan". The generated bindings
needed a dependency search path in the test binaries. The new overlay
retains public type declarations and test modules, with the original
function bodies bypassed. The host still holds the plan and public
Rust representations. No experiment changes shipping Rust.

[observed] All 45 seeded mutations failed a test. The unmodified suites
passed 164 exact-plan tests and 25 exact-core-eval tests. Two link
checks require an unstripped test binary and an allocation assertion
for a damaged tail remains ignored upstream. A separate client passed
seven checks of constant and dynamic calls, exact borrow identity,
both incorrect sizes, locale fallback and compiled messages. The
overlay preserved each of the three test modules byte for byte.
Coverage uses wc -l at the pin. The brief counted one more line per
file than the physical newline count.

## Mutation campaign

[observed] The pre-audit seed-1 sample included 40 faults for each of ten
implementation files. The [results](mutation-results.tsv) record 396
refusals and four [equivalent changes](mutation-survivors.tsv). Each
unchanged copy had to pass first. The sample excludes shared files,
the unchanged base snapshot, test fixtures and reproducers. It does
not exhaust the possible changes.

[observed] Three request mutations always selected the wrong slot or
failed to terminate. A fourth mutation removed the placeholder error
break, which can leave the cursor at zero. For these four long runs
we also isolated the faults independently of the runner's execution
timeout. Replaying just the private tests rejected each of the three
request changes in test_plan_texts_wrong_size on all three builds.
In a separate scratch case the pinned Rust placeholders iterator
yielded no names for `.word {ok}`. A single operation-3 replay of
that case passed unchanged and failed on all three builds when
strings.lsrk line 93 continued past the invalid declaration. These
extra probes are outside the 1,487-vector count.

[observed] The new hour loop checks the end before indexing. The
surviving change at line 10 merely makes one extra end check. At
audit line 17 the preceding equality branch excludes equality. At
common line 30 base_compare also checks lengths. At surface line 72
the decimal writer always has enough space for an unsigned byte.

## Independent audit follow-up

[observed] A builder can expose a table before validation. Matching
the Rust result on unordered keys required matching the midpoint
sequence and final equality check at the pin. A successful comparison
at an intermediate midpoint can become a miss. The 84 additional
cases also distinguish duplicates by row identity. They appeared in
three failing batches before the fix and passed after it.

[observed] The original interpolation experiment crossed the ABI
once per callback with a growing prefix of the input and all previous
replies. Even an equal-cost callback made total work quadratic. A
five-word cursor now uses 40 bytes on both target widths. The caller
keeps the same immutable pattern alive across calls. The cursor
contains integers only. The first scan checks UTF-8 and tracks the
byte limit without allocating. A second scan builds the resolved
span list and output. The host retains one input copy with encoded
replies, a borrowed pending reply, and an exact-size result with a
one-byte tag. For the large client the pattern is 90,000 bytes, the
packed request is 170,012 bytes and the tagged output is 80,001
bytes, before spare vector capacity and K arena storage. The cursor
probe checks 20,000 piece visits for 20,000 adjacent names. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the integration measurement.

[inferred] The two passes avoid exposing a K arena or allowing host
callbacks to reenter a live edit. The tradeoff is a second parse and
an ABI call per name. The work count rules out the old rescan on this
input. It gives no evidence of parity with optimized Rust, which can
hold borrows from several strings at once. A future integrated profile
should separate the cost of calls from packing, copying and parsing.
The current K slice interface suffices for this fix.

[observed] The lead changed shared sources after the previous run.
The runner now records each shared digest and the digest of the whole
join. A separate faults mode reruns the sampled mutations and compares
all fields except elapsed time. The default gate checks the rows,
reasons and source locations without requiring kmutate on the replay
machine. The shared base snapshot still lacks the whitespace helper
in later snapshots. Native differential tests now check that table
for each Unicode scalar in the pinned Rust toolchain.
