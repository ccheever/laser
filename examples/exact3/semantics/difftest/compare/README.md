# Contract difftest comparison group

See [the crate API](../README.md) and [ownership plan](../PLAN.md).
Run `./check.sh` with the same environment as the crate. Pass `k` for
a portable replay with no Rust checkout. The root check also builds
the joined library and runs the unmodified crate tests in scratch.

## Shrinking

The event tags follow DtEvent. Keep a job of twelve u32 cells and two
disjoint u32 buffers as long as the input. All must stay alive and
private to one job. Call dt_shrink with reply 10 for runner, 11 for
divergence or 12 for normalization. Keep the tags unchanged until
completion. The caller implements only the requested operation.
Each continuation consumes the previous request exactly once.

| Request | Action and reply |
|---|---|
| 1 | Boot a driver with the trial events and retain the opening observation. Return 0. |
| 2 | Run the event indexed by job[11], append its lines and return settle's delivered flag. |
| 3 | Report to seen and return the predicate result. Drop the driver. |
| 4 | Compile the trial. Retain the plan on success and return the success flag. |
| 5 | Run one trial through check. Notify seen if observations exist. Return 0 for other verdicts, 1 for divergence or 2 for error. |
| 6 | Transfer the trial observation to the retained result. Return 0. |
| 7 | Propagate the original check error. |
| 0 | Finish and release all scratch. |

The trial prefix has job[6] entries. Normalization returns that prefix.
The retained best has job[5] entries. Both hold original event indices
in order. The attempt counter is job[9] low and job[10] high. An
unaccepted observation is scratch. The caller retains the original
until a publication request. All case metadata remains immutable.
dt_shrink_groups publishes exclusive group ends for direct consumers.

## Observation comparison

dt_seed_of uses the UTF-8 bytes of the case name. dt_compare_project
drops a lifted state line, removes a numeric component suffix in a
handler name or leaves the line unchanged. Zero means unchanged and
all ones means drop. Other values encode the deletion start in the
high u32 and the exclusive end in the low u32.

Pack a string vector as concatenated UTF-8 and exclusive end offsets.
All elements, including empty ones, retain their own end. dt_chunks
returns indices of step starts. dt_omitted_at accepts a compared-line
index and three scratch words for the first module-move annotation.
dt_compare_flatten returns the required length of a u64 span table
and fills the supplied prefix. Allocate the returned count and retry
if short. Each span packs start and exclusive end. The caller retains
both raw vectors and the two filled tables until dt_compare returns.

dt_compare returns DtVerdict tag 0, 3 or 5. On divergence the first
detail word is the compared line. Include the raw pair and the Lean
span table in the result. For unsupported observations the last three
words identify kind, start and exclusive end of the explanation.
Kinds 1, 3 and 4 borrow runner bytes. Kind 2 borrows Lean bytes.
Append dt_compare_suffix for 3 and 4. Drop both tables after copying
the verdict. Reuse the lead's refusal decoder and raw step scanner.

## Property companions

dt_sidecar_path takes raw Unix bytes. In checking mode only a complete
corpus component permits a sidecar. An all-ones u64 means skip. Other
lengths are the required byte capacity. Retry short storage at that
capacity. dt_sidecar_load requests a stat and a read before validating
UTF-8. Keep the path and read buffer through the parser call. A missing
sidecar ends the operation. Propagate I/O errors unchanged.

dt_sidecar_directive returns the number of spans and fills the supplied
prefix. The packed offsets are start and exclusive end. The refusal
decision uses the first expected reason, looking inside each diagnostic
message independently. dt_sidecar_tests requests exploration or the next
script. dt_sidecar_report receives failure names in observation order
and produces an ordered prefix of announcement indices. Only that prefix
is published. Detail cell 1 indexes a missing directive on status 1 or
an unanticipated failure on status 2. Status 0 ends a successful check.

## Recorded semantic gate

dt_gate_mode selects the recorded, re-derived or refresh path.
dt_gate_program and dt_gate_input enumerate the fixed table and the
digest inputs. The first call with no capacity returns the size and
zero ends enumeration. dt_gate_walk requests a directory listing.
The host supplies the relative names. Keep the name table until
dt_gate_order's entire permutation has been consumed. For each read,
dt_gate_frame writes the exact length-prefixed name, presence byte and
optional length-prefixed contents. For large inputs dt_gate_header
writes only the name, presence byte and optional u64 body length.
Lend the corresponding body immediately after that header. Drop the
frame and bytes after their last loan. Rust still reads one complete
file at a time, as in the original implementation.

dt_gate_hash returns lower-case SHA-256 with an optional newline.
For a stream, start total at zero and provide eight u32 words and
64 pending bytes. dt_gate_piece updates all three. Nonfinal reads
return zero on success. A final loan can be empty. It returns 64
or 65 bytes and consumes the job. Codes 1, 2 and 3 indicate short
state, insufficient output and length overflow. Code 4 denotes a
hex encoding failure. The [adapter](oracle/gate_adapter.rs) limits
each file body or module loan to 65,536 bytes. It releases the
digest state after the final call.

dt_gate_checksum checks the exact checksum file. dt_gate_same compares
a fresh derivation with recorded bytes. Call dt_gate_publish with the
mode and number of successful operations. Codes 1 through 4 request
directory creation, a temporary write, rename and checksum write. Codes
5 and 6 request comparison with the record and checksum validation.
Zero ends publication. Stop on the first failure. A successful rename
remains visible even if the checksum write failed.

## Preparation and batches

dt_batch_plan receives the case count, requested width, available core
count (zero if unavailable) and DIFFTEST_JOBS bytes. Its three words
give the width, number of batches and number of workers per phase.
dt_batch_claim consumes a ticket under the caller's lock. All ones ends
that worker. Use a fresh zero ticket after the first phase joins.
dt_batch_range yields exclusive bounds for preparation and final drain.

dt_prepare chooses file or source compilation, emission, observation or
the specific failed result. dt_batch_label constructs a program or tag
label. dt_batch_slots maps successful preparations to consecutive Lean
inputs and reserves all ones for a refusal or emission error. Keep those
errors in the original slot. Each batch owns its complete preparations
until paired with the Lean output. dt_batch_result orders the property
checks, projection and comparison, preferring a property error only when
the observations agree. A host error in a batch interrupts the ordered
drain after all workers join. Drop subsequent holds without publication.

## Expectations and programs

dt_expectations_on consumes the DtItem tags and a zeroed three-word
cursor. Request 1 evaluates the expectation at cursor[0] against the
step at cursor[1]. Return the result as passed. Code 2 means an
unexpanded clock, 3 a failed expectation and 0 success. dt_expect_view
accepts packed step lines and the quoted ID and value. For state tests
use the plan projection and the predicates supplied by scripts.

dt_collect chooses ignore, retain or descend for one path. Pass Unix
path bytes and the host's type flags. dt_corpus_variant selects stored
or prerendered variants. dt_corpus_name returns the required capacity
and fills the entire new name on success. Keep the original seed for
the stored case. dt_explore consumes packed boot lines and a zeroed
five-word cursor. Request 1 taps the ID in the half-open interval at
words 3 and 4, 2 lands input and 3 advances the clock by word 3.
Zero ends the stream. Retain the lines until both passes finish.

Pack each file with dt_corpus_key before sorting with dt_gate_order.
The path loan uses Unix filesystem bytes with no NUL. The destination
needs twice the path length plus one byte. Concatenate only the filled
prefixes. Keep the permutation through the last file. Equal path
components preserve the original order, including repeated arguments.

Start each file with action and reply zero. Keep the path, source and
script buffers live until dt_corpus returns zero. Replies are 0 on
success, 1 for no property file or no script, 2 on error. A present
but empty property file still returns 0.

| Action | Operation |
|---|---|
| 1 to 3 | Canonicalize if possible, read, then get the project-relative name. |
| 4 and 5 | Request the property cases or ordinary scripts. |
| 6 and 7 | Record the script error or explore the file. |
| 8 and 9 | Extend with stored or prerendered variants. |
| 10 | Transfer the cases in their current order. |
| 11 | Transfer a property error and skip the file. |
| 12 | Refuse the corpus and drop the unpublished result. |

## Directory traversal

Start dt_directory with three zeroed words, the root path, a gate flag
and reply zero. Keep the latest path and one stack of open directory
handles for the job. Call again after each completion. Do not retain
a loan to the path. K owns descent, filtering, depth and unwind order.

| Request | Action |
|---|---|
| 1 or 4 | Stat the current path for file or directory respectively. Return 1 if true. |
| 2 | Open a directory and push a handle only on success. |
| 3 | Read one entry from the current handle. Replace the path or return 1 for end. |
| 5 | Publish the current file to the caller's list. |
| 6 | Release the last handle. |
| 7 | Return the first failure after all open handles have been released. |
| 0 | Finish normally. |

Other successes return 0. Return 2 for error or 3 for cancellation.
The second word is the number of live handles after the last operation.
The third word retains the first failure status. The job terminates at
0 or 7. A new search requires a new job.

## Recording

The fresh gate uses `dt_record_next`. Start with five zeroed u64
words and keep them exclusive to the job. The words identify the next
request, case, observation or program index, observation count and
whether a quoted string continues. Supply the actual lengths of the
three input columns and program list on every call. K stops at the
shortest column, matching the original two zip operations.

| Request | Loan |
|---|---|
| 0 | Start with empty data. |
| 1 | Give the current case's observation count in lines and empty data. |
| 2 | Lend the indexed observation. |
| 3 | Lend the case name. |
| 4 | Lend the replay hash. |
| 5 | Lend the input digest. |
| 6 | Lend the indexed program path. |
| 7 | Publish the accumulated bytes. End the job. |

Requests 2 through 6 accept UTF-8 fragments. Set more when another
fragment of this field follows. An empty field needs one final empty
fragment. The adapter lends at most 1,024 bytes at a time. Supply six
times the fragment length plus two bytes for quoting and plus 64 for
output. Append the returned prefix once. A negative result leaves the
job unchanged. Discard that call's bytes before retrying. The status
codes match the packed writer below, with -3 for a short job, invalid
request or unexpected data on requests 0 and 1.

### Packed input

Pack each case as name, module hash and raw Lean observations. Pass the
observation counts separately. Append the input digest and the program
names after the last case. dt_record writes the version 2 JSON object in
sorted key order with a final newline. The quoting scratch needs at most
six bytes per input byte plus two bytes for the longest string. Keep
the data, exclusive ends and counts live through a retry. A nonnegative
length commits only that prefix. Negative results discard the output.
Code -1 requests more output, -2 refuses invalid UTF-8, -3 refuses a
malformed span or count table and -4 requests more quoting storage.

## Comparison harness

The seven probes select 50 entries. For each one the harness requires
both an early exit and a changed K reply to break the check. The
scheduler probe carries the fault flag into its worker threads. A
failed assertion, divergent verdict or missing batch must follow a
witness from the changed binding. The third trial substitutes the Rust
answer after the altered call. It must restore agreement at the
[observed boundary](research.md).

The local harness and adapter sources occupy 1,875 Rust lines, 924
Python lines, 711 K replay lines and 30 shell lines. The shared reply
proxy adds 54 Python lines at the crate root.
