# Session history audit response

The independent review of 9103dc16d5 reported VERIFIED WITH GAPS. Its
227 independent inputs agreed and all ten seeded changes failed. The
reviewer ran out of disk space in Cargo. The runs below are this lane's
own measurements on Laser 3214567e49 and Rust 1.100.1 at fa6a2bcc0b.
[Coverage](coverage.csv) retains the ten reviewed statuses.

## F1 · Dependence on the K answer

[The generator](oracle/generated.py) now compiles the shipped
[reply adapter](oracle/adapter/replies.rs) and the record reader from
[the record adapter](oracle/adapter/record.rs) alongside the pinned
methods. The reply fixture supplies authorization, engine turns and a
delivery callback. It compares verdict, refusal, offered work,
absorption, outstanding tickets and the test delivery result. The
record fixture supplies a journal, checkpoint lookup and a controlled
turn projection. It compares the ordered records, including checkpoint
and URL. Separate query traces exercise the adapter's state and request
readers. The live engine comparison remains a separate Cargo run.

The generated test binding can flip a successful ses_history_report
answer or zero a successful ses_record count after the native call.
Both must cause a failure in the named comparison. Each failed on
trace zero. In a scratch copy I also kept the report call but branched
on the Rust verdict as the reviewer proposed. Ordinary comparison
passed 4,096 traces. The changed-answer control rejected that adapter
with `adapter ignored changed K result`. The separate skipped calls and
stock body substitutions measure call coverage.

## F2 · Missing turns

I added [the incomplete journal](oracle/short.rs) first. With one
engine turn and a longer journal the reference passed. The old
projection exited 101 at record.rs line 89 with length 1 and index 1.
The projection now checks the turn before calling recorded. Both arms
skip missing turns and preserve intervening edits. The test appends
one, two and three missing entries and checks Last, At and both forms
of Since. It also appends 513 presentation resets. The generated
reader covers missing, equal and extra engine turns.

## F3 · Loans wider than u32

[The page reader](pages.lsrk) keeps u64 positions across 256-row
loans. A full output page leaves the next input offset in the scan.
An exact final fill must never consume the same input twice. Held
and retained tickets are merged in ordered intervals. Each released
ticket is processed in turn order and only its first release writes
the origin and cursor. This avoids the old flattened release array.
The reply reader also scans bounded pages, stopping on the first
matching delivery even if its detail is absent.

* The two record bodies ran with logical journal positions above
  2^32 on this 64-bit host. Portable tests cross that boundary for
  ranks, cursors, request items and release origins. No multi-billion
  element allocation was attempted.
* The live release test checks 1,025 held keys against a denser
  retained map and overlapping release lists on two real turns.
  It checks every omitted ticket and its earliest issuing turn.
* Wide query tests split a 72,000-byte field across byte loans.
  Individual subjects, layout strings and diagnostic buffers still
  require single representable loans. Rust owns nested API values and
  supplies the resident and engine payloads described in [NOTES](NOTES.md).

## F4 · Exit status and evidence publication

`./check.sh` returns zero when the reference comparison and all
controls pass. [The audit](oracle/audit.py) compares test totals,
failed names, statuses, assigned cases, the first complete failing
notes record, walks, bindings and generated evidence. The live
comparison also checks the conditional dialog diagnostics. The
independent all-green flag `rung3.ok` stays false while stock fails.

[Publication controls](oracle/publication.py) change a failure name,
empty the dependent binding list and remove one isolated case. Each
must fail validation while the previous file remains byte-identical.
Only a validated result replaces evidence.json by atomic rename.
Run `./check.sh parity` to audit the saved result.

## Mutation evidence

I recomputed the original 11 fingerprints from their recorded Git
revisions. The new [input manifest](oracle/sweep-inputs.json) lets
the full check and parity check verify the same digests and current
replay files without Git history. The [index](oracle/sweeps.tsv)
includes the compiler and revision for each sample. All vendored
base files match snapshot 007, and verdict matches model.

Only pages.lsrk needed a new sample. The first sweep accepted two
weakened preconditions. [Wasm](oracle/wasm.js) now checks a single
output row and an empty release page for the contract error. Portable
tests cover the adjacent valid sizes. The second sample rejected both
and finished with 39 refusals and one timeout. Changing `lo < hi` to
`lo <= hi` can repeat the same midpoint forever. Across all 12 files
the 470 samples include 465 refusals, three timeouts and two
[equivalent shortcut removals](oracle/mutation-survivors.tsv).

## Rerun results

The full [check](check.sh) exited zero with the lane variable unset.
The [evidence](evidence.json) records parity true and rung3.ok false.
In a source export without a Rust tree, the frozen Wasm replay and
saved audit passed. Changing only the first linked failure name made
the saved audit exit one on cases_failed.

| Check | Result |
|---|---|
| Lean native64 and wasm32 | 241 approved sites, 77 residual checks on each |
| Regeneration and portable replay | 265 Rust observations plus 18 K tests, 283 per arm on native O3, ASan/UBSan, Pilot and Wasm |
| Generated comparison | 14 groups of one million, including 70,300 invalid UTF-8 inputs and 2,086 NaNs checked by class |
| Directed controls | 51 mutations, 29 skipped bindings, 18 stock substitutions and two changed K answers rejected |
| Stock and linked exact-session | Each passed 432, failed 11 and ignored 76 with identical failed names |
| exact-session-host-engine | 14 of 14 on each build, 16 distinct K bindings on the linked run |
| Isolated assigned tests | 19 passed, four failed. All 12 paired scroll walks agreed on 115 reads and 842 cumulative turn entries |
| [Direct provider join](providers.json) | 285 per arm including archive and sources |
| [Full session join](joined.failure.json) | The checks group rejects its vendored test_steps.lsrk during assembly at 31a620780c |

Four record_cli tests fail on both builds. The first actual record
matches across builds for all 3,723 characters. The fixture expects
sites 2 and 3 at line 16 and both builds produce 4 and 5. Seven other
stock failures are outside this group. The additional exact_native
dialog target fails at line 137 on missing Interim. A separate
constructor control exposes missing journal and field publications
at lines 24 and 124. The original fixtures and tests remain unchanged.

Rung 2 covers 819 partial source lines and 769 replayed test lines.
The two blocked test files total 613 lines at rung 0.
