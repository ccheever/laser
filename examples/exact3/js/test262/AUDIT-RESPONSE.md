# Test262 audit response

The audit at 31a620780c confirmed the metadata implementation and
identified one missing boundary check. No production parser change
was needed. The row remains complete at rung 2.

## F1 and reviewer mutation M2

The Rust harness now harvests the following complete inputs, including
the refusal text. They run in the focused stage and the full check.

| Input | Rust result | K replay |
|---|---|---|
| `/*---*/` | unterminated metadata block | test_meta_20 |
| `/*----*/` | unterminated metadata block | test_meta_18 |
| `/*-----*/` | unterminated metadata block | test_meta_17 |
| `/*------*/` | empty metadata | test_meta_19 |

In a disposable copy, changing the closing search from `mark+5` to
`mark+4` failed test_meta_17 on optimized native, sanitizer and Pilot.
The original implementation passed. The regular fault batch now
seeds that edit every time. These examples also exercise the paged
reader, starting at a synthetic absolute offset of 4,294,967,294.
No 4 GiB allocation is implied.

## Other audit observations

- **M10** changed the space-hash comment opener to a bare hash.
  The focused stage now rejects it on test_meta_8, 22, 23 and 41.
  The new flow and block cases distinguish a real comment from a
  hash embedded in a value.
- **M11** changed the escape for NUL. The focused stage now rejects
  it on test_meta_21. The invalid phase contains an interior NUL.
  Both page formatting and the ordinary diagnostic are checked.
- **M1 through M12** have corresponding controls in oracle/faults.py,
  including the failure classification when the opening marker is
  absent. The tests use edited copies of the relevant K call chains.
  A compilation error or missing test cannot pass this gate.
- **Flag lookup** now has a dedicated runtime omission control.
  T262_SKIP=lookup returns the missing index, since zero would be a
  successful first match. The unmodified rules test
  metadata_reads_flow_and_block_lists_and_negative must fail its
  assertion on the raw flag. K calls t262_flag internally, so the
  fault batch also replaces that predicate with false. The separate
  source and discarded-result controls remain in force.

## Additional sweeps

The latest base snapshot is 007. The five vendored files match it
byte for byte. The compiler pin is 3214567e49a7. Only metadata,
streaming and bytes received new parser vectors. Their focused stage
uses the same committed cases in Wasm first, followed by native and
Pilot for any surviving program. For example, in a disposable copy
with the tools and build directories set in the environment, run

```sh
kmutate meta.lsrk --root . --max 40 --jobs 2 \
  --fast 'python3 -B oracle/sweep_stage.py meta fast' \
  --run 'python3 -B oracle/sweep_stage.py meta full' --out meta.tsv
```

Initial samples are retained in oracle/audit/initial. Two metadata
edits exposed the empty quoted suffix and unknown status paths. Two
streaming edits needed phase spelling versus length and scalar versus
block continuation cases. A byte edit needed trailing multi-byte
whitespace. The new cases are test_meta_tail,
test_meta_stream_transitions and test_bytes_utf8_tail. Each changed
behavior also has an explicit regression fault in oracle/faults.py.

The repeated samples in oracle/audit refused 40/40 metadata, 39/40
streaming and 40/40 byte edits. Nine long-running edits exceeded the
Wasm execution bound, first at 30 seconds and again at five seconds.
They are included in the tool's refusals. The remaining streaming
edit falls through to the same newline and cursor updates, as recorded
in mutation-survivors.tsv. The main check verifies the current receipts
against the exact selected tests, joined K sources, compiler pin, runner,
vendor bytes and TSV files. Earlier sweeps of unchanged modules remain
historical receipts. The check regenerates the Rust vectors independently.

## Verification before further CLI work

The full check passed on the merged compiler. Lean approved 1,226
of 1,887 sites. Each of native optimized, sanitizer, Pilot and Wasm
passed 471 tests. The harness ran a million generated comparisons per
operation across 17 operations. All 62 targeted K faults and the
fixture mutation failed. Both native suites passed 41 cases, and
records, ledgers and normalized output matched over 482 tests per
engine. All 99 source substitutions, 33 runtime omissions including
lookup and 74 discarded results were refused. The audited coverage
statuses and rungs are unchanged.

## Follow-up on the partial CLI row

The adapted driver now lends result rows and payloads to workers.lsrk.
K publishes the state of each job, checks the row set before return
and handles a disconnect in two steps so that it can record the exit
status. Rust still controls process handles, locks, thread and pipe
lifetimes, physical allocation, I/O and final report assembly.

The first worker sample refused 37 of 40 edits. One survivor appended
the rest of a reply to every failure. Rust ignores extra fields for
Failed and retains them for Refused. The new test_jobs_answer_14
checks the former, test_jobs_answer_3 the latter. The repeat sample
refused 38 of 40. Both remaining edits flip an ignored argument on an
event that returns before inspecting it. See mutation-survivors.tsv.
The worker sweep uses oracle/worker_stage.py workers fast and full with
the same limits as above. The combined repeat samples for the four
edited inputs refused 157 of 160, including the nine bounded runs.

## Final verification

A clean archive passed sh check.sh from a different working directory
on compiler 3214567e49a7. Lean approved 1,248 of 1,912 sites with
664 residual checks. All four backends passed 489 tests. A separate
replay with RUST_TREE unset passed all 489 on the three native arms.
The Rust differential ran one million cases for each of 18 operations.
All 64 targeted edits and the separate fixture edit failed.

The original and mixed runs each passed the same 41 unmodified cases.
Both engines matched across 482 records apiece, normalized output, ledger
and six command errors. The child probe matched for one and two workers,
including the exit status, and matched on timeout. The source check
rejected 72 restorations and 29 disabled helpers before Rust type
checking. At runtime 33 omissions failed unmodified tests and two more
failed the worker probe. Each of the 74 bindings observed in the stock
tests had a failing witness when its result was discarded. See
[evidence.json](evidence.json) for the counts and individual controls.
