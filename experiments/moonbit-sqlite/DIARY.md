# MoonBit SQLite reader — development diary

This is an agent development diary, not a human usability study. Times are UTC;
the experiment began on 2026-10-21. Observations below were recorded during work.
Lane-specific details live in core-diary.md and fixtures-diary.md. Conclusions
belong in REPORT.md and [Research LLP 0003.006](../../llp/0003.006-moonbit.research.md),
where observations and inferences are separated.

## 07:12 — Scope and baseline

The user authorized a bounded MoonBit SQLite reader, a diary, and an analysis of
what the experience teaches Fire. I found no `moon` on PATH or existing ~/.moon.
The repository has substantial unrelated staged work; this experiment owns only
experiments/moonbit-sqlite and a short addition to the existing MoonBit research
LLP. I will not commit or stage the other work.

The current Fire goals have evolved beyond the earlier conversation: goal 4 now
targets exact2, snapback4, and Exposé, and goal 1 prioritizes successful reasoning
and complete-change wall time before token savings. This experiment evaluates a
portable data module, not replacement of those products.

I split implementation and independent fixture/oracle construction between two
Sol agents on this local machine. Fixture expectations come from Python's SQLite,
not from the reader. I own host integration, measurements, and interpretation.
This is one coordinated development episode, not a controlled model comparison.

The supported API exposes physical stored record fields and rowids. In particular,
an INTEGER PRIMARY KEY alias occupies a NULL field in its physical record; the
rowid carries its value. This avoids introducing a SQL parser simply to imitate
SELECT output. The API and fixtures must make that distinction explicit.

## 07:13 — Toolchain bootstrap

I read MoonBit's installer before running it. It would write a tarball in HOME
and potentially change shell configuration. Instead I downloaded the SDK and
matching core archive into this experiment's ignored local tools directory.
The first invocation failed with permission denied: extracted binaries needed
the executable permissions that the official installer applies. After chmod,
the downloaded toolchain reports moon 0.1.20261020, moonc v0.10.16+b1a0e846e,
and moonrun 0.1.20261020. This bootstrap friction belongs to my manual install
path, not to the normal MoonBit installer experience.

The actual SDK files are under .tools/node_modules/moonbit-sdk, with a .tools/moonbit
symlink, so the repository reference checker does not recursively inspect a
third-party SDK. No user-global installation was changed.

## 07:16–07:19 — Integration and independent checks

The core lane reached its first working JS implementation after consulting the
installed core interfaces. The fixture lane independently built SQLite files and
obtained results through SELECT/PRAGMA. Initial direct comparison passed 18/21:
the three mismatches were a fixture protocol mistake (blob field named value
instead of the agreed hex), corrected without changing the bytes SQLite returned.
The next direct comparison passed 21/21.

The core reviewer then noticed that fixture strings claiming astral Unicode
coverage actually contained the literal U0001f680. The fixture author corrected
them to a real rocket character and verified the oracle contains it. Two
non-finite REAL fixtures were added: SQLite can store infinities, while our finite
JSON-number protocol cannot represent them. The explicit response is unsupported.
This produces 23 cases, including nine malformed and six unsupported inputs.

The TypeScript 7 compiler asked for an explicit rootDir in this small separate
package; adding it fixed the host compilation. This is TypeScript setup friction,
not a MoonBit compiler defect. Generated MoonBit declarations reference a helper
moonbit.d.ts; we retain the generated declaration separately and validate the
actual runtime envelope in the hand-written host adapter.

## 07:19–07:22 — Test-generator mistakes and a useful Unicode boundary

My first full-corpus MoonBit test generator tried to construct a read-only JSON
variant. The compiler rejected it. I also put whitebox test
imports under the blackbox-test configuration. Warnings printed the full enormous
single-line fixture literals, exhausting the harness's 8 MiB output buffer.
These were my generator/import mistakes, not parser correctness failures.

After three unsuccessful generator revisions I changed its approach: explicit
JSON field extraction using current interfaces, whitebox imports, and chunked
array literals instead of enormous source lines/concatenation expressions.
That exposed a real cross-language representation hazard in my generator:
JavaScript String.slice cut an astral character between UTF-16 surrogate units,
creating an invalid MoonBit Unicode escape. Chunking by Unicode scalar values
fixed it. The fourth revision had revealed this new issue; changing that boundary
then produced the first complete passing run. Logs from earlier attempts were
partly overwritten before log rotation was added; I retain the error descriptions
here and the later raw logs. I am not counting repairs as compiler defects.

At 07:22 the integrated run passed 23 fixtures plus three focused source tests
on each of JS, Wasm-GC, and native. It also matched SQLite expectations through
both adapters in Node and headless Chrome 155. The file-picker demo worked, with
no browser page errors. A separate 500-case seeded mutation run on JS returned
envelopes without uncaught exceptions; 50 also agreed with Wasm. Mutated unused
bytes can legitimately remain accepted. This is not a full integrity checker.

One no-op JS release build measured 16.1 ms; changing an error diagnostic and
rebuilding measured 91.8 ms. These single small-package observations exclude SDK
installation and core bundling and say nothing about large-project scaling.

## 07:25–07:30 — Reproduction and review

I exercised bootstrap.py from the retained archives. Its first run failed because
this Mac's Python is 3.9.6 and tarfile's filter argument is newer. I replaced that
API dependency with explicit archive path/type validation; the local install and
core bundle then succeeded without touching user-global state. An immediate
second invocation reused the installed SDK as intended. This is an experiment
bootstrap mistake, not a MoonBit language issue.

The second complete run passed again and added clean-package measurements:
155 ms JS and 191 ms Wasm-GC with bundled core retained. Runtime medians varied
between runs, so single observations are unsuitable as precise backend rankings.

An independent Sol static reviewer found that my TypeScript boundary validated
error.code using String(), admitting an array containing "invalid" as if it
were the string "invalid". I required a string explicitly and added the exact
counterexample as a regression. I also changed integration to compile the actual
generated MoonBit declarations and helper, removing the earlier import suppression.
The resulting full run passed. This supports treating generated type declarations
and runtime validation as separate responsibilities.

The reviewer also asked for retained evidence behind the claim that SQLite
independently rejected selected corrupted fixtures. The fixture lane had performed
ad hoc checks, but those were not reproducible from the initial checked-in script.
I requested executable reference probes and a distinction between SQLite format
rejection and Python's Unicode decoding policy before retaining that claim.

## 07:32–07:40 — Evidence reconciliation and handoff

The retained SQLite probes show eight integrity-check failures. The invalid-UTF-8
fixture passes SQLite integrity and bytes queries, then fails Python's string
decoder. Two other corruptions return rows from SELECT despite failing integrity.
This sharpened the report: an independent oracle must check the claimed property,
and our stricter Unicode policy must not be described as SQLite format validity.

The last full integrated run passed the corrected fixture corpus, all three
MoonBit targets, generated TypeScript declaration checking, both Node CLIs,
both browser backends, and seeded mutation probes. I also checked the oversized
file path without reading the entire file. Repository checks passed, and a
temporary git index checked new files without staging them or altering the
pre-existing work. Compiler diagnostic logs are retained as JSON strings so their
original padding does not cause source-diff whitespace errors.

The second independent static review, Grok, had not returned after over twelve
minutes. Its network process was still alive. I kept it asynchronous under the
repo's rule that verification slower than 60 seconds cannot block the handoff.
The raw result will be retained only if actually received; it is not counted as
a completed review. The analysis and verification do not depend on that opinion.
This external-review tail took longer than the first implementation/correctness
loop, illustrating why process overhead belongs in end-to-end agent wall time.
