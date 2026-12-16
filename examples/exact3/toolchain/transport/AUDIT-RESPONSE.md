# Transport audit response

The four rows remain at rung 2. The reviewer found a host difference
in the oracle and two gaps in mutation coverage. No production decoder
answer had to change for those findings.

## F1. Socket sync errors differ between macOS and Linux

A failed sync on a real Unix socket still runs through the original
release function and the K driver. The oracle also runs the same
Rust function body with a fixture supplying each syscall failure.
It requires the live failure to match the corresponding fixture,
including its code, reason and absence of a remedy. A directory sync
must succeed.

Run `./check.sh fixed`. The full transcript includes both errno 9
at row 486 and errno 22 at row 487. Both are compared byte for byte
on every run. All 869 original rows remain in order. The new Linux
row carries the exact text the reviewer saw. The clean macOS checkout
passed the K build with RUST_TREE unset, then all 876 comparisons and
128 adapter controls in a fresh Cargo target. This lane had no Linux
host for a second native run.

## F2. An error inside an unknown field could hang a mutant

Rows 603 through 608 add an unknown x field to an otherwise valid
commit. The three valid children are [true], {"a":true} and [1].
Their partners [tru], {"a":tru} and [1,] must all produce
`toolchain.record-invalid` in Rust. K must make the same decision.
These inputs exercise flattened data, which serde must deserialize
even when no named field consumes it.

Both `./check.sh fast record` and `./check.sh mutate` pass on the
original decoder. In a scratch copy, changing the condition at
record.lsrk line 119 to just `event==0` made each check exit 1
with `RuntimeError: node run.js timed out after 10s`. The native
comparison runs the fixed cases first with a 60 second deadline.
The generator and compiler processes also have deadlines.

## F3. Head survivor and outdated compiler samples

After a scalar or a failed initial pull, the next event is end or
a sticky error. It cannot satisfy the required unsigned sequence
event. The reason for the equivalent line 28 edit is now in the
group's mutation-survivors.tsv.

The seven selected files are protocol, head, settings, errors and
request from the review, plus stage and record for their new vectors.
Each sample uses compiler 3214567e, seed 1, at most two workers and
40 faults. The first stage runs the relevant Wasm vectors and private
guards. The second uses the full committed Wasm replay. Earlier
samples retain their original pins and manifests where available.

The refreshed samples refused 277 of 280 faults. The focused stage
refused 273 and the complete replay refused four more. The other
three preserve the answer. Head line 11 still classifies an empty key
as unknown, line 28 is the initial pull above, and record line 103
checks two predicates which agree for every complete key. The
unchanged files retain 150 samples with one equivalent route edit.
All four reasons are in mutation-survivors.tsv. Run
`python3 -B oracle/receipts.py verify` to check all 15 files.

The first sweep also exposed premature HTTP timeout publication,
a missing default case in the reason tests and insufficient private
parser checks. The additional guards check state before and after
the clock reply, known and unknown reason tags, a scalar archive,
truncated values and short input and output loans. The revised
samples for request, protocol, head and record refused those edits.
The sweep runner clears its old output before starting, so a failed
unchanged baseline cannot be counted as a new sample.

## Remaining Rust work

K now requests the two Linux CA environment variables only for the
empty-store diagnostic. The oracle checks the order and absence of
reads as well as the resulting text. Rust still supplies the values.
The other boundaries are listed in coverage.csv. Caller-owned body
storage, arbitrary serde deserializers and captured worker closures
remain outside K. The unmodified fetch test is replayed.

## Verification boundary

On macOS the serial run passed all 96 unmodified toolchain tests
in both stock and overlay. The joined suite reached 29 of the 32
transport bindings. The three entries xtc_release_decode,
xtc_release_read_reason and xtc_roots_text still lack calls in
that suite. The isolated controls exercise all 32. The corresponding
test results and the previously observed parallel deadline failure
are recorded separately in evidence.json and evidence-parallel.json.

Both serial CLI runs passed 166 tests and failed the same fixture,
every_cli_id_is_produced_by_its_fixture, on the wording of
push.evolution-refused. The full command exits 1 at the joined audit.
The 12 million Rust comparisons, 128 influence controls, 876 fixed
cases plus the private suite, and 210 seeded refusals passed.
