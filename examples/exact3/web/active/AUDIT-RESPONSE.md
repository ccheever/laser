# Response to the independent web active audit

The audited source was 03cc742837. This response describes the experimental
branch. Rust still ships. The coordinator owns the independent verdict.

## F1. Distinguishing regressions from stock failures

The check runs the original web and dependent suites before installing
the adapter. Both runs use the same pinned source, host, environment,
offline sandbox and Cargo arguments. The raw exit codes and failures
remain in [integration.json](integration.json). [controls.json](controls.json)
compares the test names, counts and panic locations. A failure confined
to the adapter, a different panic site, a lost test or an unexpected
process exit fails the check. Original tests in this group's four files
and the separate design probe must pass. This is a regression gate, not
a claim of rung 3. The small [gate tests](oracle/compare_test.py) accept a
shared failure and reject changed names, locations, missing results,
infrastructure errors and a bad exit.

## F2. Which implementation answers

* [The auth harness](oracle/auth_guard.py) derives the entries from the
  adapter. It builds eight separately selectable substitutions from the
  original auth.rs. Each gives the same answer, but must lose its
  corresponding generated binding call. Another pass changes each
  result after a successful foreign call. An unchanged transcript in
  that pass would mean a discarded answer. The ordinary run must
  match the [recorded trace](oracle/auth-calls.tsv).
* The host build script has one entry. The Rust control has no K trace.
  K must deliver four reference requests and three requests in the
  Cargo build, each paired with its completion. Failure tests require
  calls to the K diagnostic. [The linked test](oracle/negative.rs)
  compares the actual module from Cargo's OUT_DIR with the standalone
  K build, distinguishes it from Rust's reader and checks the embedded
  base64 bytes in a live publication.
* [The Wasm probe](oracle/reader_guard.py) derives three names from the
  shim. It lends the stock reader's answer for one export at a time.
  Identical output must be accompanied by exactly one missing call.
  The production module also replays the full committed reader corpus.
  The partial page and reply rows retain their own call transcripts
  and four focused bypasses. Those are subset checks.

## F3. Reader piece limit

The Rust harness counts pieces independently at 511, 512 and 513.
The last case repeats the auditor's `___[^1]: n\n` input 256 times.
The rejection buffer has room for the mutant's 8,202 bytes. A short
buffer would mask the bug. The replay checks the 512-piece bytes and
requires refusal at 513. The check seeds R1 explicitly. The native
generator also compares prepare, parse and size, including invalid
UTF-8 and maximum-length lines. The bracket-scan equivalent R5 is
documented in [the survivor ledger](mutation-survivors.tsv).

## F4. Build failures

Before changing K, the four [Rust panic vectors](oracle/build-errors.tsv)
failed in three cases on all three arms. The original Markdown exit
already matched. [The stand-in compiler](oracle/arguments.rs) can fail
either process or remove its own disposable executable before the second
spawn. The Rust oracle and linked K adapter must now give identical
panic text. The replay replaces the OS-specific Debug value with
`@io` in both input and expectation. The linked comparison uses the
actual host bytes. The host also preserves the two printed directives
and the Cargo diagnostics for missing OUT_DIR or RUSTC. A completion
with status 3 covers B1. The K-mode payloads, exact and short buffers,
and malformed replies have separate tests.

## F5. Reader memory debt

One reader instance reserves 4,194,304 u32 words of scratch, **16 MiB**,
plus 16 KiB of input and 128 KiB of output. [The paired Wasm run](wasm-baseline.json)
measures both initial and warmed linear memory and the module bytes
before embedding. This cost remains open. The initial Markdown layout
alone cannot size the loan. Flattening reserves additional space for
the piece table and text. See [research.md](research.md).

## F6. Design-mode publication

Both full suites run the original mechanism matrix. An additional
[probe](oracle/design-probe.rs) verifies the row names, exercises
dynamic-property and head with design-mode and the two preceding
mechanisms, and requires all 384 publications to qualify on each side.
A failed matrix remains a failure even when the smaller probe passes.
The earlier [Update 6 reruns](oracle/matrix-reruns.json) remain available.
An [extra comparison](oracle/matrix-update7.json) passed all ten
matrix tests on both sides. The [stock Rust reproducer](oracle/active_theme_probe.rs)
isolates a stale theme cache when plan allocations are reused. Of
10,000 lookups, [4,995 returned the wrong name](oracle/theme-reuse.json)
and gave the same BadColor error. All recovered on structurally equal
fresh clones. This defect belongs to plan/kernel-helpers. It does not
prove the exact cause of the old process's failure or exempt a failing
adapter test. See the reproduction steps in [research.md](research.md).

## F7. Rust account vectors

The [same input driver](oracle/auth_cases.rs) runs in the stock and
linked modules. [The transcript](oracle/auth-cases.jsonl) contains
the first and repeated lowerings with interned strings, fetch and
header rows, plus activation bytes before and after each edit sequence
and the exact errors. The K replay includes gates 0, 1 and 2, distinct
issuer and session values, absent web configuration, missing and doubled
edits, hooks and adjacent turn anchors. A1, A2 and A5 are permanent
mutations. The adapter now preserves successful activation edits when
a later edit fails. Existing plan strings are lent individually and
K resolves the first matching id, avoiding a single concatenation
of the whole plan's pool.

## Reproduction

Run `./check.sh check` with the environment described in [README.md](README.md).
The production joins and committed K vectors also run with
`./check.sh verify` without a Rust source tree. The join checks the
bytes of the sliced providers. The base files are compared with the
newest published snapshot by content. The test runner checks the
Update 7 report version, success, entries, statuses and individual
tests. Reused samples keep their original compiler pins. The sweep
fingerprints include vendored files, test inputs and the recorded pin.

## Update 7 results

The [first run](oracle/first-check/evidence.json) exited 1 with a new
paint failure and an inventory error. A fixture wrote between a test
name and its status. The [second run](oracle/second-check/evidence.json)
also exited 1. The 52 failures matched stock, but a Cargo progress
message joined the beginning of a stock test line. Both forms are now
in the parser tests alongside negative cases. The [second log replay](oracle/second-check/replay.json)
passed the corrected comparison and receipt checks on the same results.
It preserves the original failed receipt and records the hashes of the
replayed inputs. This is a replay of the gate alone.

The [third stock matrix](oracle/stock-matrix-update7.txt) failed with
BadColor for match-region+design-token. The linked matrix passed. The
audited head+design-mode failure did not recur in these three full runs.
The third linked library failed a different paint test at proof_plans.rs
line 94. It found zero changed styles instead of two. The [isolated case](oracle/unbound-case.json)
passed 50 times per side. The [paint probe](oracle/active_paint_probe.rs)
demonstrates a related problem in stock plan helpers. With the exact
token and colors from the first failure the stock cache delivered
[4,999 wrong styles](oracle/paint-reuse.json) in 10,000. It did not trace
the keys used by either failed test. No paint or matrix failure is
exempt from comparison. [REPORT.md](REPORT.md) gives the final counts
and outstanding blockers.
