# Web data audit response

## Second review

The five source files remain partial and the two unclaimed test files
stay at rung 0. The publication and Caltrain home test files require
the original Rust assertions with K calls. No row claims rung 2 or 3.

### F1. Ignored fields in evaluator refusals

The original K reader called base_pull on each unknown value. The
reviewer found valid skipped values on which the reader returned status
2. The adapter then decoded the line in Rust. I reproduced that class
with failing K tests before editing protocol.lsrk. The compact table
oracle/ignored.tsv includes the reported array depths 127 through 134,
200, 1,000 and 100,000, six object depths from 127, the raw FF byte,
a lone high surrogate and 1e99999. The review lists the array depths
but gives only a lower bound for the object depths. I used 127 through
130, 200 and 1,000. Controls include depth 126, malformed syntax,
invalid escapes, raw controls, short numbers and nested object keys.

The new web_data_ignore borrows the key buffer to store one closing
delimiter per open array or object. Depth is bounded by the input
length. It validates JSON grammar and escapes without converting ignored
numbers or imposing Unicode validity on ignored string contents.
Top-level keys, id, detail and source still require valid Unicode.
The adapter uses serde_json only to render an error after a K refusal.
An unexpected successful Rust parse now fails the check.

oracle/replay.py replays the compact cases through depth 1,000 on the
three K arms and Node wasm. oracle/generated.rs runs the entire table,
including depth 100,000, through the native binding and the pinned
Refusal derive. It compares status and decoded fields. A second million
generated refusal lines include nested objects and arrays, escaped
surrogates, malformed bytes, large exponents, truncations and
insertions. The existing million lines still run separately.

### F2. Mutations and bypass controls

| Fault | Check |
| --- | --- |
| m2, missing detail accepted | test_web_data_missing_detail also checks missing id |
| m4, CR omitted from JSON whitespace | test_web_data_digest_whitespace verifies the decoded bytes and suffix offset after space, tab and CR |
| m5, raw U+2029 | test_web_data_quoted_separators checks both occurrences of U+2028 and U+2029 in a complete resource row |
| m9, wrapping invalid span | test_web_data_provider_span checks a zero-length span at the end and one byte past it |
| K always reports status 2 | oracle/review.py checks failure on valid object, sequence and ignored-value cases |

The native comparison includes the original resource quote function,
inline script sanitizer and row format from the pinned web source.
It now checks a million quoted resource names including both line
separators, adjacent code points, markup and escape characters.

oracle/bypass.py discovers the bindings referenced by the adapter.
For each binding oracle/bypass.rs tests an early return, replacing the
native result, and both faults with the same expected scalar. The latter
checks use test-only markers on ABI exit and forwarding of the return
slot. The probes check the binding boundary. Rust tests exercise the
installed adapter separately. A successful Rust fallback in the
Refusal adapter would have hidden the fault, so that path was removed.

The mutation fast stage runs the transitive K subset. The second stage
rebuilds the mutated join and invokes oracle/limits.py, including every
generated comparison. Only a failed named replay or an assertion in the
running comparison can reject a fault. Invalid builds remain errors.
The original five malformed exclusive ranges are recorded in
oracle/failures/mutation-build-errors.txt. Executable changes omit the
first iteration at each of those sites. The mutation-index change
initially survived. test_web_data_first_write_index now rejects it.
The other four changed loops also fail named cases.

### F3. Clean checkout and integrated controls

The audit machine filled its disk during harvest. Linux completed all
three harvest tests and regenerated the 11 entry, 92 ESM and 27 argument
vectors byte for byte. The stock and linked suites run in separate
scratch copies with offline Cargo. The harness builds the optional bake
binary explicitly. It compares target sets, total and ignored counts,
and failed names scoped to each target, including the original filters
and dependent. A build error, missing summary, absent publication trace
or new failure fails the comparison. Stock failures remain visible in
the raw counts and keep full rung 3 unavailable. The reviewer ran the
earlier vectors on Darwin. I could verify this revision only on Linux.

## First review

The audit found two gaps in the check. Its 46 edge inputs and 1,500,034
generated Count inputs gave no differing answers. Those are the reviewer's
runs and are excluded from our totals. The five source rows remain partial.
Publication and Caltrain home remain replayed at rung 1. Neither the live
reply nor the authored-data test file earns replay credit.

## F1. Evidence and the Rust comparison

The old join recorded 784 declarations. The reviewer found 863. The
updated facts join, resource input iterator, file maps and diagnostic
bridge bring the group build to 887 unique root declarations. The release builds under compiler 3214567e have
2,996 approved sites and 1,655 residual sites on each target. Run
`./check.sh` for the joined builds, vectors, comparisons, mutations and
integration. Run `./check.sh bench` separately for the Count baseline.

The old error lost its cause when the harness retained only the end of a
rustc command. The replacement uses a disposable Cargo example, passes
the binding library by its archive hash, and runs the executable Cargo
reports. It leaves dependency selection to Cargo. Failures preserve the
full diagnostics under the scratch directory and in the failed run's
evidence. The comparison checks 432 list diagnostics and the generated
reader and storage cases. The original macOS failure could not be diagnosed
from the truncated log. The rerun host is Linux.

## F2. Link failures and the unchanged control

On Darwin, check.sh resolves clang before adding the scratch driver to
PATH. The driver selects the native linker from xcrun when the compiler
requests lld. It passes wasm arguments through. Argument forwarding was
tested on Linux. This run cannot establish macOS 27 SDK compatibility.

`./check.sh k` runs a real rejected program and regression checks for
missing and invalidated entries, link failure, a failing unchanged
control and a completed failing test. A separate Linux trial made clang fail the unchanged Count link. The
compiler invalidated the entry and mutate.py returned 2 with build_error.
Each per-file sweep first tests an
unchanged copy. For each mutation, oracle/outcome.py requires a complete
three-arm report for the same path and the expected test names. It checks
the counts, exit status and named failures. The audit matches the changed
line and replacement with the replay record. Build errors, missing controls
and unresolved edits are counted separately and fail the check.
`./check.sh mutations count.lsrk` runs the Count sample on its own.

`./check.sh vectors` also runs the four earlier Count faults and the five
from the review against the same passing control. The exact failed test
names are in rung2.fault_tests in evidence.json.

| Fault | Inputs that distinguish it |
| --- | --- |
| m1 | The literals 5 and 05 distinguish a digit from a leading zero. |
| m2 | An empty literal is refused and 0 is accepted. |
| m3 | U+10000 and U+10001 have adjacent low surrogates. U+10FFFF exercises the top of the range. |
| m4 | A 16 MiB argument is accepted. One more byte is refused. |
| m5 | Two one-byte owners consume xx exactly. A trailing x must be refused. |

## F3. Wasm availability

Both target builds run unconditionally. The harness locates wasm-ld on
PATH or in the Rust toolchain and supplies a versioned scratch name for
clang when needed. `./check.sh k` also runs every exported replay test
under Node and checks its return status and Boolean result.

## F4. Compiler patterns

The review found no changed answer. The join checks declaration uniqueness.
The Count oracle includes oversized and noncanonical literals, malformed
UTF-8, the upper u16 boundary and supplementary scalars. The private tests
exercise truncated owner data, invalid spans and short output buffers.
`./check.sh` checks the vendored base files against snapshot 007, runs
native differentials and executes the same K cases on the three test
arms and wasm. All seven base copies match the snapshot byte for byte.

## F5. Reviewer cleanup incident

The reviewer reported ending other work with a process-name match. No
such cleanup occurs in this harness. The benchmark waits for the PID
it starts. The check waits for its own mutation worker and Cargo jobs.
No change to the port or coverage follows from the incident.


## Shared interfaces after the review

The three affected files each remain partial. The K map builds input
and module maps and merges them at attachment. The K JSON reader now
handles positional refusals and nested additional fields. The K report
builder imports the diagnostic owner's typed records. The adapter
transfers fields directly. The evaluator still needs serde compatibility
for malformed responses and ignored values beyond the base limits.
The generated comparison includes a million map merges, a million
evaluator reports and a million checker reports against Rust. The
adapter probes test both returning early and replacing a computed value.


## Checked outcomes before the typed diagnostic import

The final clean replay passed 224 tests per target without the Rust
source tree. The nine Count changes each failed a named test after the
control passed. Of 160 sampled edits, 151 reached test failures and
four were equivalent. Five changed an exclusive K range to invalid
syntax. The check counts these separately and reports failure. See
oracle/failures/mutation-build-errors.txt. The sample left no unexplained
survivors. Two diagnostic buffer edits and the short Refusal descriptor
edit survived the first sample. The added boundary cases now reject all
three. A truncated five-word descriptor returns the capacity status
before any writes, while six words hold the three field spans.

## Typed diagnostic check

At 1e9f76b0ba the two reports share one ABI binding. The clean export
reproduced the 224 tests on all four targets and the native library
matched byte for byte. The Count control passed 63 tests. All nine
dedicated faults failed named cases. The two changed K files each
passed the control and refused all eight sampled edits. With the retained
samples the totals are 153 refusals, two equivalent edits and five
syntax errors. The same five invalid edits kept that run red.
