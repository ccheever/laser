# Carrier audit response

The reviewer found gaps in the checks and no incorrect carrier result.
The K implementation is unchanged. The channel replay, adapter, evidence
writer and mutation controls changed. The five Rust rows keep the
reviewer's rungs.

## F1 · Depth 64

oracle/trace.rs asks for powers of two followed by ticket zero. It then
submits two answers for zero in the current generation, receives the
first and drains the rest after process loss. The Rust methods record
the action, queue length, sent count and ordered capabilities. Trace 16
takes 63 branches. Trace 17 takes 64. After 65 asks in trace 17, Rust
admits zero and the queue grows from zero to one. The duplicate leaves
one notice. Shortening ses_c_path to 63 iterations failed trace 17
alone in a separate run of the original and both audit mutations.
The directed batch includes this edit as "short crit-bit walk".

## F2 · Growth and saved rows

The binary trace now uses eight bytes each for sent, queued, generation,
serial and delivery count. Only opcode, action and ended use one byte.
Replay begins with 16 visible words and retries dispatch and admission
on status 3 using ses_carrier_grow. The 4,096-word local backing is a
test fixture. Trace 18 holds 300 pending tickets and 300 queued answers.
Trace 19 checks the order of 300 capabilities in a single loss drain.
Each operation compares the counters against the Rust oracle.

test_ses_carrier_saved_boundaries tests every size from 0 to 73 bytes,
including 24/25, 48/49 and 72/73. It counts cells independently, tries
a loan one word short, checks rollback, retries with the exact capacity
and checks a short read followed by an exact read of the metadata and
bytes. Changing +23 to +22 failed this test alone in the separate run.
The directed batch includes "short saved chain". The unchanged suite
passed all 36 cases on native O3, sanitized native, Pilot and Wasm.

## F3 · Evidence from the command

Run ./check.sh from the group directory. The committed evidence is
the file written by the command, including the package results and
comparison flags. The earlier manually added receipt_replay and
isolated fields are gone. Optional pipe checks have separate logs.
The supplemental pipe command now resolves libraries from Cargo's
compiler-artifact messages. It requires no preexisting deps directory.
The build-only command passed with RUST_TREE set to a nonexistent path.

## F4 · Directed replay inputs

./check.sh refresh ran the batch without a cache. All 31 faults had
runtime witnesses on the three-arm suite. The batch reported 155 passes
and 124 expected failures. No unmodified control failed. The new
oracle/km/directed.inputs.json binds the generated program, compiler
pin, seven shared K modules, types.lsrk, vendor/base/text.lsrk,
implementation files, vectors, helpers, generator and seeds. Run
python3 oracle/receipt_test.py to check the pin and each of 25 file
dependencies separately. A miss reruns the directed tests.

## F5 · Behaviour decides mutations

oracle/sweep.py marks stale samples historical and omits their counts.
A source edit no longer fails replay at the receipt check. The earlier
startup run stays archived at its original pin because the channel
vectors used by its combined command changed. Only the channel vectors
changed among the four implementation areas. The new channel sweep used
two jobs, 40 edits and the channel-only Wasm stage first. It refused 39
edits there and ran the full Wasm suite on the remaining edit. No edit
timed out. The one survivor changes the ignored return from ses_c_free
after relinking the cell. See mutation-survivors.tsv and
oracle/km/channel-audit.tsv.

## Adapter fallback and retention

The probe still checks all 43 generated bindings for both omission and
a default return after calling K. For failed(), a separate control now
changes the first byte of the successful K output in the test binding.
Rust returns "canary: probe" and the adapter must return "Canary: probe".
A bypass using the original Rust failed() body cannot produce the change.
Repeating the reviewer's format! substitution in the adapter failed with
"failed() discarded K's text". The byte check specifically covers this
diagnostic. It does not prove the provenance of every other Rust value.

On retire the host releases the payload vector and truncates the word
loan to the header left by K. The probe checks retirement, a new ask
and cancellation. A live channel still retains its high-water capacity.
The single u32 word index and byte-slice limits remain. The channel
does not own the engine reply bodies or captured host callbacks.

## Coverage and dependencies

The saved-row and message comparisons each agreed on one million inputs
including UTF-8 boundaries, malformed sequences and long multi-cell
sources. Each accepted 488,472 and rejected 511,528. Lean approved 158
sites and retained 144 on each target. The vendored text provider equals
the newest snapshot 007 and also matches 005 and 006.

carried.rs remains partial and carried_tests.rs replayed at rung 1.
calls_tests.rs and captured_calls_tests.rs still need the resident
actor and journal. calls_cli.rs still requires the CLI, engine and
host filesystem fixtures. The group owns the only five coverage rows.

## Supplemental runs

An identity edit passed the channel Wasm stage. In separate copies the
M6 and M13 edits compiled successfully, then failed saved_boundaries
and trace_17 respectively with status 0 and value 0. See the directed
batch for their three-arm checks.

The first pipe resolver found two serde artifacts and stopped. Cargo
built one for build scripts and one for the target. The updated resolver
uses the session target's debug profile to disambiguate the libraries.
The optimized supplemental rerun consumed the saved Cargo JSON stream
from the unmodified private workspace. Both executables passed 8/8
with debug assertions and overflow checks. See oracle/pipe-audit-opt.txt.
