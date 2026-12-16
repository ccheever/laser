# Studio audit response

## F1 · The clean check rejected base 007

The old check required the label 006 even though the six files were
identical in 007. The vendor directory now records 007. The host and
Studio API copies were refreshed from the integration branch too.
The check prints a matched publication for each base file. It compares
the bytes to the newest publication and the digest to the committed
index. A later publication of the same bytes is acceptable. A detached
mutation copy can use the index when it has no siblings.

## F2 · The diagnostic could swap the host for the scenario name

The reviewer's edit at text.lsrk:61 passed the previous replay.
The old case used the same string twice. The Rust client now asks
the pinned board for both orderings of `x` and `unavailable`.
The saved K tests compare both the message and the fix byte for byte.
The unchanged implementation passes. With the same one-line edit
the new replay returns 1. The full check changes each field in turn
and requires a failed comparison for both edits.

## F3 · The server was missing from the inventory

The 1,425-line binary now has a [dedicated row](server/coverage.csv).
I added the missing row here before the independent server package
landed. Its own inventory now owns the single row under R6. The parent
table counts only the three assigned files. The unmodified binary
remains the dependent for the board test. For additional evidence a
separate build in this directory replaces
nine server helpers with calls into server.lsrk. The adapter passes
borrowed bytes, translates result types and records calls. The original
request loop, authentication, routing, JSON processing, scheduler, CLI
and filesystem operations remain in Rust.

The check compares all nine helpers against the pinned private Rust
functions on 91 fixed and 1,000,000 generated inputs. It compares
complete failure responses, tests every header-token byte and rejects
nine separate adapter bypasses. Run `./check.sh replay-server` for the
committed K cases. These checks exercise the helpers in this directory. They do not
establish results for the independent server lane's implementation.

## F4 · Debug formatting at the boundary

The library row now names the Rust formatting of the host's Record,
Answered and Verdict values. The adapter supplies these opaque details
to K. K chooses which diagnostic to issue and assembles the message
and fix. The public transcript and refusal vectors compare the results.

## Mutation records

All 215 sampled edits were refused. No edit timed out or survived.
The [per-file record](oracle/kmutate-pins.tsv) associates each sample
with its compiler, source digest and replay command. The original 135
rows for the five unaffected files retain their original pin. The two
new samples each contain 40 edits. The [individual results](oracle/kmutate.tsv)
are separate from the hand-written faults checked on every full run.

To reproduce an inputs digest, use the recorded revision and start
SHA-256 with the compiler pin and a NUL byte. In sorted path order,
append each relative path, a NUL and the 32 raw bytes of that file's
SHA-256. Include every .lsrk under Studio except the separate api
package, plus order, vendor/order and vendor/base/SNAPSHOT. The digest
covers the actual fixtures and dependencies of that revision. The old
samples are historical results. No current-compiler count includes them.

## Verification

The [full archive run](evidence.json) passed with K 3214567e on
macOS arm64. Each Laser arm and WebAssembly passed 288 saved tests.
Both Rust board builds passed 9 tests. The original server and the
helper replacement each passed 5. Canvas passed 7. The [study](research.md)
records the earlier connection reset and browser failures, the
launcher used for the passing run and the separate build without
a Rust tree. The reviewer's SDK and Linux remain untested here.
