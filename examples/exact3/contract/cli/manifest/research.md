# Manifest port study

## Measurement rule

Measure the final construct lookup on one UTF-8 app-auth-required error.
Use the same immutable error and sum every returned offset. Include the
ABI and validation. Run 200,000 calls per sample, discard one warm-up pair,
then alternate the order over nine pairs. The second Rust measurement
tracks noise. Report nanoseconds per batch and allocated bytes per lookup.
Inspect the optimized bindings and both bodies for allocation. This is a
baseline for one query and cannot establish integrated parity.

## Dependencies

Use the lead's unmodified vendor/base snapshot for JSON and Unicode and
the plan entry predicate for names. The manifest needs its own decoded
value index to retain order, duplicate handling, numbers and subtrees.

## First slice

The [raw results](bench.txt) show medians of 10,400,685 ns for Rust
and 66,928,741 ns for K. Each batch produced the same checksum. Both
borrow a suffix from the same 92 input bytes and do no heap allocation
during lookup. K validates UTF-8 on the foreign call. The typed Rust
reference can trust it. The shared machine and noisy Rust controls make
this unsuitable as shipping evidence.

The initial mutation check reported
`40 seeded, 36 refused, 1 timed out, 3 SURVIVED`. Changing the
decrement to zero stopped progress. All three survivors changed the
grant length overflow check. Test that check directly at the two
adjacent u32 lengths to avoid allocating 4 GiB.

## Entries

The index uses an arena of numeric nodes and one decoded byte loan.
Objects keep sorted links and the last equal key. Insertion into an
unsorted object can be quadratic. A missing row is distinct from null.
The iterative JSON writer runs only on reachable subtrees. Error paths
come from parent links with array positions recorded on insertion.
The statement forms in directory.lsrk and layout_graph.lsrk informed
the local ownership model. Neither example was changed.

The entry run matched 239 Rust results including the Caltrain entries,
the watch cases and configuration boundaries. All 240 tests including
the refusal probe passed on the three native arms and Wasm. The
native comparison also ran with a destination one byte too small.
The grant sample now refused 39 of 40 with no timeout. The remaining
comparison has an unreachable equality case, recorded in the ledger.

## Authentication and manifest queries

Native replay now matches 906 cases with both normal and short output
loans. This includes web account refusals, authentication field order,
placement validation, environment choice, painter opt-ins, window text
and the AppDrop key ID from the Rust unit tests. The loader stages
reachable declarations from the lead's grants and Forma copies.
The typed request consumes a parsed Value serialized for transport.
The ABI borrows environment bytes. Reading those variables belongs to
the host. The selection, validation and precedence belong to K.

The entry sample initially accepted a fault skipping the last
case-insensitive comparison. The first valid manifests only compared
names of unequal length or equal spelling. A new success vector uses
two distinct five-byte names against the watch reservation.

## Inspection and schema

K owns the node arena and key links. An append to an already sorted
object or an array is constant time. An out-of-order object key scans
the prefix. Duplicate keys replace the live link and leave the retired
node in the call arena. The document releases all nodes together.
Deep shuffled objects can take quadratic work. A separate stack walks
schema rules. A choice keeps the diagnostic checkpoint only when there
is one candidate. Other alternatives discard trial errors before
counting successes. Mixed numeric comparison distinguishes a u64 at
its maximum from a floating value at 2^64.

The table contains the pinned rules and their original messages. The
40 distinct expressions use K matchers for this vocabulary. The
spelling check uses the published two-pass syntax suggestion logic.
The table comparison detects changes to the schema even without a
matching vector. Private Rust tests also introspect schema fragments
and compile arbitrary patterns. K translates escaped code points,
the end assertion and leading negative lookaheads. The general resolver,
regex parser and lazy compilation cache remain Rust.

The shared base snapshot supplies JSON events, quoting, decimal
conversion, SHA-256, base64, UTF-8 validation and Unicode case and
character properties. Local code owns JSON object equality, duplicate
handling, pointer escaping, surface and environment precedence, locale
and identifier checks, stream deserialization, shape validation,
diagnostic ordering and the file request protocol. The plan text
grammar comes from plan/texts and the record and writer definitions
from the lead's plan vendor tree. The check assembles their reachable
declarations in scratch.

## Host and compiler boundary

Generated-source inspection asks first for app.json. An unreadable
file ends selection. Absence hashes as the sentinel word none. When
a generated file exists K requests its receipt and checks the trimmed
UTF-8 digest before allowing a generated read. A separate stale query
models the different treatment of an unreadable authored file.
The Rust workspace opener and canonical directory lookup remain
host operations. Their full session and credit histories are not
replayed by this group.

The strings owner orders directory names and checks the stem before
asking for bytes. A prior table suppresses a case-insensitive duplicate.
A missing base reports every accumulated error. Other error lists stop
at 20 published diagnostics. Serializing prior replies on each request
makes the comparison shim expensive for large directories. K sorts raw path bytes
with a stable merge, retaining the original slot as an ID. The ordered
capture contains pairs so even repeated lossy names survive. Conversion
to UTF-8 for display and hex encoding for unreadable UTF-8 contents
happen through K. Each outstanding read still uses the host's real path.
The transport cannot represent a frame longer than u32::MAX.

The stream oracle reuses the private methods from the pin and parses
a root component with contract-syntax. The account oracle keeps the
original decision bodies and supplies small compiler inputs for
collection partitions, imported resources, source headers, plan calls,
source locations and retained grants. No source resolution or compiler
replay credit follows from these projections. The overlay now calls
the K decisions with live compiler projections. The header reader comes
from contract/lower, copied unchanged under vendor/lower. The adapter
passes word kinds, bytes and span handles. Rust still resolves the
plan call, source use, kept grant names and actual source paths.

## Check history

The grant slice passed 56 tests. Early manifest runs passed 240, 907,
1,020, 1,084 and 1,270 tests per target while adding cases. Early
mutation findings included a dead visit flag, an overwritten opcode
dispatch, an unused schema branch, color and wildcard rules, float
equality, alternative selection, watch validation mode and missing
file requests. Removed the dead flag, switched to exclusive dispatch
and added examples or protocol probes for the others. A later fault
removed the push that advanced the context workspace loop. A counted
loop bounds progress independently of the mutated body.

The original 24-method overlay passed the response controls for
every installed method. A second binary changes a loan at the binding
boundary. First the caller has to observe the new result. Then a
selectable fault discards it and executes the original method on the
original input. The test must now fail with the named method. The
control binary is separate from the unmodified suites. It contains
the selectable faults together, with one active per process.

The subsequent byte sweep composes valid and malformed JSON from seed
0x82213647 with all 256 byte values, control characters, UTF-8 failures,
surrogate escapes, integer and floating notation, array nesting up to
and past the reader limit, and repeated keys. The grant checks use the
same stream for the names and suffix text. Inspection compares syntax
refusals on malformed inputs. For accepted documents it varies a
shadowed member of seven source documents and checks the full tuple
against the captured publication diagnostics. There are one million
spellings across a smaller set of distinct documents. This
sweep does not generate a million filesystem histories or a million
independent compiler states.

## Earlier comparisons

A nested comparison mutant ignored two unequal numbers inside
otherwise equal arrays and objects. A strings mutant dropped an I/O
error because the first probe stopped at a later pending read. The new
probes descend to unequal leaves and finish that later read. The
protocol probes also include malformed platform and language bytes
and an invalid operation. Separate directed faults omit or change a
published diagnostic in each of the strings and account checks.

The 28-method run observed the binding response at all 28 call sites.
The publication test failed when creating its inotify handle in the
adapter suite and passed in isolation. An action inference test failed
in the stock suite and in an isolated adapter run. The two suites
had the same failure counts with one different name on each side.
That revision failed the comparison.

## Expanded comparison on 3214567e

The unchanged baseline and expanded overlay each reproduced the same 117
Contract failures as their stock control. The original captured inputs
still run. The adapter now installs 37 method bodies. Every entry's
substitution control observes an altered K reply, then rejects the
original Rust answer with the named assertion.

Seed 0x82213647 now also varies widgets, activities and watches against
the unmodified methods. Seed 0x9e3779b9 drives raw Unix paths, ordered
diagnostics, read errors, expressions, directory permutations, header
tokens and raw tables. Each category runs one million iterations.
The expression oracle records the unchanged translation's calls to
Regex::new. It compares all arguments in order, without claiming matching
or compilation of arbitrary expressions in K. The table oracle uses
the original flat reader, base-missing text and plan message validator.
No adapter entry in this group takes a floating-point parameter. JSON
numbers are checked by their published values and errors.

The new application code is split across publication.lsrk, expression.lsrk,
directory.lsrk and strings.lsrk. The first three have small Wasm replays.
The fourth uses a reduced join with the fixed locale vectors before
running the native oracle. The skipped push mutation would loop forever
with a nonempty hex reply. The new replay covers that path and the
30-second Wasm runner deadline rejects the nonterminating program.
The survivor ledger lists the ten equivalent mutations. The final four directed
faults fail actual result assertions. No check counts an unused import as
the omitted diagnostic.
