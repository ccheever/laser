# Session wire study

The first five cases use Cursor on the pinned receive implementation.
They compare the unconsumed oversize slice and the exact boundary using
a count and the last two lines. The unmodified integration test uses
complete 16 MiB buffers. K calls host_receive, host_reply and host_problem
from the copied session host. The write cursor handles short writes,
interrupts, zero progress, failure and flush. Rust loans the current buffer,
performs stream calls and maps error values to and from io::Error.

## Typed data and display

The join uses base snapshot 007 for UTF-8, numeric conversion, JSON,
escaping and Value order. The other joined dependencies are unchanged
copies from 6af607bf61. Only the temporary join strips imports and
normalizes the two-space indentation in the digest source. The shared private schema and display helpers use the same
compilation unit. Public numeric records and editable loans can now
cross K files. The directory and layout graph examples
informed the publication rules. No code from them was necessary.

A typed record has a schema ID and canonical bytes. The base key
index sorts object keys. A record instead has declaration order, so
sa_field, sa_value and sa_end locate the next typed field and sa_member
visits it in that order. The cursor stores either a schema offset or an
array position. The explicit stack can hold 128 nested calls. Digits
0–9 encode the first hundred IDs and letters A–X extend the tens place.
The stack retains offsets only. A second owner may reuse every temporary
buffer after publication. The committed K tests exercise exact and short
output, invalid input, previous contents and refusal without publication.

The two work records are defined in handles.lsrk. The installer generates
the consumer-facing Rust structs from these rows in the scratch workspace.
A result uses base_index for validation and sorted key links.
sa_value_bytes copies the original token for every surviving number,
including numbers in nested values. Findings go through the diagnostic pool, parser and encoder.
The pool requires a fresh zero node on each call even if the caller reuses
its allocation. K owns the choice to reject an invalid record or request
more output or temporary space.

The record module uses the same schema visitor. For a clock reading it
decodes the compact or paired representation using the engine codec.
For a Studio operation it projects the upstream st_member table into
temporary field rows. Using the Studio field table directly avoids duplicating the
variants and lets the session schema resume after the nested value. Selection uses
the sorted Value codec after checking string values. Publication, steps,
file ranges and mounts are typed records. K packs the rows used by
host_mount and host_build_text. The K projection owns Cited::of and
the text paths include Change and Stated::lines. The display caller
loans serialized bytes. K creates the canonical record in an arena
and the caller copies the completed text to Formatter.
The Rust adapter retains public type declarations and generated trait
implementations for Rust callers. It has no original formatter bodies.

## Limits

The original API includes open generic send and receive functions.
Serde implementations can be user-defined. The adapter still calls
Serde for conversion of consumer types. For a recognized local type
K traverses the schema at run time, normalizes fields and checks the
frame. Unmodeled external payloads in the main API, including engine
questions, host commands and scene revisions, keep their supplied JSON.
K cannot supply arbitrary foreign constructors or reproduce custom trait
errors. These remain gaps in src/lib.rs. See the lane reproducers.
The wire tests cover canonical typed values, selected positional and
object encodings and invalid forms. They cannot establish equivalence
on every possible noncanonical input, error string or allocation failure.

## Verification

The runner reharvests 279 answers from the pinned Rust implementation.
The generated source must match oracle/vectors.lsrk before replay.
Forty private K checks exercise behavior invisible at the Rust interface.
The installed adapter reproduced all 279 answers and passed the original
reply-limit test and the 14 engine tests. The engine is an actual
consumer through the exact-session re-export. The K build has no Rust
source dependency. See evidence.json for the commands and counts.

## Typed conversions and audit checks

All three source rows are partial. WorkHandle and OpenVerdict plus
seven structs in lib.rs and eight in record.rs now call a K visitor.
The six remaining Serde derives in lib.rs and ten in record.rs are
listed in coverage.csv. Those 16 types can still use Rust's own
serialization and deserialization without entering the K library.
The K checks and canonical result are exercised through the installed
send and receive functions. Rust retains generic visitor dispatch,
error details and decoding outside the K schema. For objects rejected
by the Value parser, sa_validate_record asks the root schema which
keys are unknown. Only their values use base_skip_field and the
scratch stack. Known fields retain the strict reader. The adapter can
still invoke Rust for foreign or nested cases that both readers reject.
The installed probe compares a 500-level skipped field, missing and
duplicate members, bad syntax and wrong field types. It compares
WriteZero, a partial write following Interrupted, flush failure and
an initial write failure against the same Rust program.

The generated comparison links the unmodified API and the native K
archive in one process. Its initial seed is 0x5eed123456789abc. Each of
one million iterations compares a checkpoint spelling, a framed byte
sequence including the consumed prefix, Value encoding, an OpenVerdict,
a Recorded transmission, projection to Cited and the displayed turn.
The byte cases include every tag byte, malformed UTF-8, surrogate
escapes, line breaks, invalid and nested documents, duplicate keys,
and numbers outside the finite range. The fixed oracle separately
uses the full 16 MiB boundary. Among these generated cases 469,367
checkpoint strings parsed and 623,117 input frames yielded a Value.
Each iteration also compares a positional finding, a defaulted usize,
a positional record and a raw escaped Why
subject. Rust accepted 278,892 positional values and rejected 721,108.
The generated large-map comparisons use 5,000, 10,000 and 20,000 sorted
keys with a repeated escaped key. The turn display and projection inputs
are serialized typed records. There
is no arbitrary-input equivalence claim for those two internal functions.
The generator compares each result and reports the first divergence.
These paths do no platform transcendental math.

The installed suites and probes must enter all 15 session bindings in
oracle/required.txt. Another export, sa_next, is a differential
helper used by the frame oracle and generated comparison. The actual
stream path calls sa_fill. The runner disables each required call in
a separate process and checks the negative result. An otherwise
successful vector run with different output also fails the comparison.

## Mutation results

The external tool copies this directory before each change. Its command
`python3 -B oracle/replay.py` joins the files listed in order and runs
the committed cases with all three arms. See oracle/km for raw results.
The default seed was 1. The initial handle run tried 40 changes. Reusing
dirty diagnostic storage exposed the only survivor. The replay with
--seed 8 --max 1 rejected it. The directed check now also removes the
same initialization and requires a failed test. The external tool reports
any nonzero exit as refused, including syntax errors from unary plus.
The directed check requires actual test failures.

The first schema run preceded the added Studio and publication rows.
Its two survivors lacked EditPlace and Recorded.writes cases. The
expanded run found a missing StyleSet test. Replaying these same changes
with seeds 468, 874 and 133 rejected all three. An invalid Studio tag
test also rejected the missing row guard with seed 40. Two equivalent
cursor and schema mutations are explained in mutation-survivors.tsv.
The build mutation changing the second step loop to include the end
sentinel timed out. At that cursor sa_next_item repeats the sentinel.
A record mutation did the same to the loop over earlier citations.
Both timeouts are recorded separately from refusals.

The record run sampled 40 changes. Three missed behaviors now have
regressions. A style edit and a Studio edit must both take the edit
branch. A turn with empty mount lists must omit both lines. An exhausted
output loan must fail before formatting the arrival. The seeds 125, 4
and 372 rechecked those exact changes. Four further changes are
equivalent on the validated domain, as explained in mutation-survivors.tsv.
The directed runner also exercises the edit and empty-list mutations.

Use --max 40 for handles and record, 6 for wire, schema, build and
nested, and 4 for frame, checkpoint and json. The record batch used
two jobs, the other batches one. Files suffixed with a seed record
--max 1 reruns. The original schema.initial.tsv predates the extra
Studio and publication branches. The samples were taken incrementally
as the port grew. They do not exhaust the mutation space.

The additional seed 97 audit sampled three changes in every local K
file with one job. Of 27 changes, 25 were rejected initially. A pack
guard changing or to and survived. New exact and short row checks
refuse it on a repeat of all three build seeds. The other survivor,
sa_skip at the end sentinel, is unreachable as explained in
mutation-survivors.tsv. See oracle/audit97.tsv and oracle/replay97.tsv.
These samples are separate from the earlier seed 1 results.

## Timing and memory

The original benchmark workload allocates a returned string for each of 100,000
checkpoint pairs. The Rust comparator is the pinned function compiled at
opt-level 3. The K arm includes the generated slice call, a 37-byte
vector and UTF-8 conversion. Each of nine pairs checks the sum of all
output bytes and alternates execution order. On compiler 3214567e the median took
13.769 ms in Rust and 6.579 ms in K. The median paired change was
-45.3%, ranging from -57.3% to -36.9%.
Peak RSS was 1,536 KiB in Rust and 1,536 KiB in K. These process high-water marks
include runtime and executable pages. See oracle/bench.csv for raw samples.
Measurements on this shared machine varied across runs.
Neither this noisy microbenchmark nor the correctness runs establish
production parity. Full transport timings and heap profiles are missing.

## Wider consumer

The engine imports this API via exact-session. In addition to its 14
passing tests, the engine pair run passes all 51 tests across the API,
engine and conformance packages with both K libraries installed.
The direct exact-session library suite has eight failures on the Rust
pin. With both adapters it again produced 265 passes, the same eight
failures and 17 ignored tests. Five need playwright-core, two fail on
ambiguous selection and one expects three notes tests where four ran.
This suite remains a failed check. The lane blockers file has both outputs.

## First audit follow-up

AUDIT-RESPONSE.md describes the regressions, remaining partial scope
and replay commands. oracle/review237.tsv records the first audit sample for
each implementation file. oracle/initial237.tsv preserves superseded
samples, including the faults that led to new checks. A refusal in a
kmutate sample can include a compile error. Each directed mutation in
oracle/mutations.tsv must produce a positive failed-test count.

## Compiler update 4

On the same joined source, 9d7587d8 retains two more runtime arithmetic
checks than 2f0700f0. Both are in base_exact at the two significant bit
counts. I compared the residuals by function, span and kind. The shared
number converter remains identical to snapshot 006.

## Second audit

The original writer serializes a typed value before writing one line.
Its JSON serializer can construct deeper documents than the reader
will parse. K keeps the input recursion budget on receive. For send,
bit 31 on the kind identifies a serialized value. When base_accept
fails, sa_output_json uses base_ignore on the unpublished destination
to check the entire structure and enforce one complete document. It
then validates scalar tokens with the strict string and number routines.
The stack needs at most one byte per byte of output. No second fixed
depth limit is introduced. This path copies the supplied field order.
Rust supplies those serialized fields and the foreign visitor's error
on the original frame. This prevents a location in a normalized copy
from escaping to the caller.

The two installations run the same nested sends at six depths with
four payload types. For a DeliveryReport they compare full error text
on the three reported cases. A second seeded program in the same probe
compares one million refusal messages, error kinds and remaining bytes.
Four isolated sends capture successful native returns. For each, the
writer must reproduce the real line, then a different line when just
the payload or the framed line changes. See AUDIT-RESPONSE.md for
the discarded-output counterexample and the seed 491 mutation replay.

## Third audit and compiler update 5

The old Value visitor reprinted floats after a second conversion. The
new visitor uses the unmodified base index for validation and key order
and copies the scalar spans. The 127-slot array holds one resume point
for each open container within the strict reader's budget. Serialized
output beyond that budget uses the existing input-sized destination
loan. The original Rust serializer still supplies the outbound bytes,
and Serde converts the retained tokens into consumer types on receive.

At compiler 91ed8193 the new join has 1,863 approvals and 779 retained
checks. The implementation and compiler both changed since the previous
measurement. The 283 cases include two Rust displays for absent and
zero completion tickets. The direct generator matched one million exact
token records. The installed sweeps matched one million sends and one
million receives, in addition to the prior delivery error sweep.
All 62 directed changes failed tests. The new reader check verifies
that an altered K record changes the actual returned value. Both
foreign visitor fallbacks remain listed in AUDIT-RESPONSE.md.

## Fourth audit and compiler update 7

The fourth review found matching public answers but a missed substitution.
Successful results now pass eight independent challenges covering
formatting, both numbers, the parse decision and refusal construction.
The operator can inspect the resulting labels in evidence.json.
Three scratch installations that recomputed the answer in Rust
were each refused. See AUDIT-RESPONSE.md for exact inputs and outputs.

K accepts an empty row loan and builds a temporary Arena[u8] for
Recorded and Why. It lends initialized bytes to the existing renderer.
No arena survives the call. A short nonempty row remains a caller
capacity error. An empty set of three codec loans selects K-owned
256-element arrays. Larger requests still use Rust allocations.
Arena[u32] and Arena[u64] do not expose the mutable slice method
required by base_index and the diagnostic codec. A private named
function parameter cannot invoke a foreign implementation of a public
Serde trait or capture its state.

The generated observation layer checks for successful original-frame
recovery. Foreign deserialization errors still come from the original
bytes when the normalized bytes fail. This preserves the public error
position. The Rust path remains possible for inputs outside the corpus.

The fourth audit join had 1,880 Lean approvals and 771 residual checks.
Seed 701 sampled three changes per file in checkpoint, frame, record
and wire on 3214567e49a7c269f30b969994aa3e2fde1541a2. All twelve
were refused with no timeouts. See oracle/review701.tsv. The unedited
build, handles, json, nested and schema files retain the seed 593
sample from 91ed8193ec878057442a32463ff2c33e4a7b57be. The committed
Rust vectors did not change. The new private tests concern only
the four resampled modules.

## Ownership pass on compiler update 7

SaPlan holds the schema ID, output capacity and scratch capacity.
sa_plan accepts a Rust type name and the previous operation status.
Rust passes its type name and changes the size of its temporary loans.
K selects among 33 local types, sets the output flag and checks growth.
sa_format normalizes a typed value into a K arena and immediately
renders it, so Rust no longer selects a mode or handles the temporary
record. The standalone rendering and canonicalization tests still run.

The two handle rows and 15 other ordinary struct rows each have one
field table in K. sa_visit and sa_struct use sa_select to implement
the public field cursor. The same row defines the wire visitor. Rust
passes serializer and deserializer callbacks to the foreign Serde API.
It supplies typed storage and matches a K ordinal to a Rust field.
The direct visitor receives decoded keys, including byte and integer
identifiers. The wire reader still owns validation of raw tokens.
The K mask selects the next field, finds duplicates and reports missing
required fields. Positional sequences require a slot for nullable
members. Only maps can omit those members.

The generator compares a million combinations of reordered, missing,
duplicate and unknown handle members with the unmodified derives.
It also compares Revisions order and EditRefused acceptance, the
schema plan for each positional value and the combined turn formatter.
Four direct probes change individual field decisions after successful
K calls. Other probes change the selected schema, framing statuses,
omission flag, display bytes and citation. The report records the
separate skip counts and observed return changes.

Seed 827 sampled six faults in each of format, routing, handles and
schema on 3214567e49a7c269f30b969994aa3e2fde1541a2. All 24 were
refused without timeouts in the final samples. See oracle/review827.tsv.
An earlier handle mutant skipped the container branch and stalled
when the scalar cursor reached a delimiter. I interrupted that trial.
The decoder now rejects a scalar that consumes no bytes. The exact
skipped branch is a directed mutation and fails six tests. The sampler
chose a different set of lines after the fix. The untouched checkpoint,
frame, record and wire samples use seed 701 on the same compiler.
Build, json and nested retain seed 593 on
91ed8193ec878057442a32463ff2c33e4a7b57be.

The previous Lean verification approved 1,956 sites and retained 786
checks. All 292 cases passed on the three test arms and Wasm.
The 86 directed edits each produced a complete report with at least
one failed test. The installed probes caught 15 skipped bindings,
51 isolated early returns and all 20 successful-result changes. The
four normalized reads and four writer byte comparisons also passed.
Only deliberate corruption triggered the original-frame recovery marker.

## Fifth audit

The original diagnostic reader rejected positional findings, even when
the outer verdict used named fields. Updating the complete vendor set
fixed the eight observed mismatches. I check these records both at EOF
and with LF. In each seeded iteration the generator varies the finding
identifier and alternates direct and nested positional findings. The
Ended comparison uses both frame endings per numeric spelling. It covers integer zero, one, floats beginning with zero and
the two sides of the u64 upper bound. Each typed answer is compared
with the K return and bytes, including -2 on invalid forms. The separate
installed probe compares error messages, positions and unread input.

The clean comparison on compiler 3214567e used 2,554 Lean approvals and
1,177 residual checks. Rust supplied 279 fixed answers. K adds 40 tests.
All 279 answers were reproduced by the installed API. The new generated
diagnostic and Ended comparisons each ran one million times. Byte frame,
checkpoint and typed acceptance counts matched the previous run.

Seed 971 sampled six changes per affected module in format, handles,
record, routing, schema and wire. Of the 36 changes, 35 were refused.
Changing the formatter's size postcondition to false is equivalent
after successful pushes. The argument is in mutation-survivors.tsv.
The previous handler comparison let a missing-field index through in
one mutant. The exact mutation now fails test_sa_missing_handler.
The first growth-loop sweep stalled after a skipped push. The revised
code iterates over the missing count and verifies the length. The
interrupted sweep contributed no results. The 93 directed changes
each failed a test. The missing-handler case required the complete
three-arm report. The others failed the focused test driver.
The results, input hashes and runner details are in oracle/directed.json,
oracle/review971.tsv and oracle/sweep.json. Earlier samples retain their
original pins as historical evidence.

The capacity calculation saturates at u32::MAX. An additional request
then signals exhaustion. This preserves the representable range of the
ABI. It cannot cover a serialized value plus LF larger than one slice,
all allocation failures or the full native-width Rust Vec range.

## Shared K interfaces for session and CLI

The requests and waiting line counts are in SEAMS.tsv. These are counts
from the consumers. No consumer file is credited as ported here. The K
entry points and ownership rules are in EXPORTS.md. They supplement
the existing visitor, formatter and transport adapters.

Requested projects the archive's actual two channels. The reader retains
a path stack across page boundaries. Its extents are u64 positions and
lengths, including string bytes. Nested citation and handler fields use
the archive and Studio tables. Versions protect one published slot at
a time. The owner pins the pages for the returned backing ID. The
test crossing 4 GiB uses sparse logical offsets and a short byte page.

Each message slot owns one growable arena with a committed prefix.
Views of foreign data are offsets into that prefix. An encode into a
temporary output finishes before the prefix is touched. Replacements
invalidate prior views of the same slot. A failed reserve can move the
arena, so the caller takes a fresh slice for a saved span. The existing
schema checks, Value ordering, source numeric tokens and diagnostic
conversion are reused. The new reader can project a list of typed handles
and walk findings without a fixed count. The diagnostic renderer uses
the peer catalog. The wait slot stores raw plan bytes after the wire
prefix, preserves name and path order and checks the held schema on a
resume. StateRead accepts the positional pair and the named record.

The web owner's receipt parser checks revision, app, directory identity,
target and standalone publication. The CLI joins that lookup with
Why::Build, the host display implementation and Value ordering for its
output. The caller still supplies filesystem observations. The temporary
join selects complete declarations from the unchanged peer copies,
avoiding unrelated diagnostic ingestion and CLI entry points.

The shared suite substitutes the arena publication operation into 75
existing differential cases. Fourteen additional K tests cover views,
failed edits, high offsets, suspension and CLI outcomes. A single
reply contains a 5,000-byte string, the largest u64 and 64 findings.
Wasm needs a larger test stack and a new view after arena growth.
The three functions taking arena arguments are internal to that join.
Native tests use the published visibility. The same code runs for all
test arms. This gate does not establish an exported Wasm arena ABI.

To repeat the shared sample, run the following in session/api with the
compiler environment and a private scratch directory in TMPDIR.

```bash
for name in requested messages until build_why
do
  file="shared/$name.lsrk"
  kmutate "$file" --root . --seed 1217 --jobs 2 --max 6 --timeout 3600 \
    --fast '. "$LANE_ROOT/lane-env.sh" && python3 -B oracle/shared.py fast '"$file" \
    --run '. "$LANE_ROOT/lane-env.sh" && python3 -B oracle/shared.py replay '"$file" \
    --out "$TMPDIR/shared-$name.tsv" || grep -q SURVIVED "$TMPDIR/shared-$name.tsv" || exit 1
done
python3 -B oracle/shared.py sample "$TMPDIR"/shared-{requested,messages,until,build_why}.tsv
```

The check binds the sample to the joined source, tests, scripts, compiler
pin and recorded table. Of 24 sampled mutations, 22 were refused. The
other two are equivalent at their changed branches as explained in
mutation-survivors.tsv. The tests now distinguish a stale read, a
truncated build answer, an empty schema, and a 16-bit overflow. The
earlier messages sample deleted the push inside a growth loop and spun.
The final implementation uses a bounded range. All four samples were
rerun after the fixes.
