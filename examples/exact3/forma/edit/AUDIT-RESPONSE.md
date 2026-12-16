# Response to the audit of forma / edit (AUDIT.md, verdict VERIFIED WITH GAPS)

Compiler `3214567e` (update 7), merged `origin/port/exact3` at
`aa4e82d684`. Every count below comes from the run recorded in
[evidence.json](evidence.json) and the sweep table
[oracle/mutation-audit.tsv](oracle/mutation-audit.tsv); see the final
section for the run.

## F1. The check did not rerun at the integration revision

`oracle/standalone.py` asserted that the newest base snapshot was
named `006`. Base published `007` with the same bytes.

Changed: `vendor()` no longer reads a label. In a full checkout it
compares every file under `forma/vendor/base` byte for byte with every
published snapshot, prints the snapshot it equals, fails when a file
equals none, and fails when the file does not equal the newest
snapshot (re-vendor). All 17 files (now including `digest.lsrk`) equal
`007`. `vendor.json` keeps hashes only for a mirror that has no
`base/snapshot` directory. `$KPORT/STALE-BASE.tsv` lists no entry for
`forma/edit`; the `forma` row there names `number.lsrk 002`, but the
lead's `forma/vendor/base/number.lsrk` equals snapshot `007` byte for
byte, so there was nothing to refresh.

Covered by: the `vendor` stage of `check.sh` (`evidence.json`
`vendor.snapshot`).

## F2. Parentheses inside single quotes were unguarded (mutant b)

Added guard vectors (`oracle/guards.rs`, "Parentheses inside single
quotes"): 32, 33 and 40 `(` inside single quotes, unclosed, inside a
double-quoted string holding a single quote, after a closed single
quote, each as a validation row and as an applied `SetToken`.

Covered by: the replay. With mutant b applied (`ch==34 or ch==39` to
`ch==34` in `packet.lsrk`), `check.sh test` fails 2 tests; unmutated,
all pass.

## F3. A first line that is a bare `\r` was unguarded (mutant o)

Added guard vectors (`oracle/guards.rs`, "A first line that is a bare
`\r`"): five sources (a bare `\r` first line with CRLF and with LF
lines, a bare `\n` first line before CRLF lines, text before `\r\n`,
`\r\r\n`), each with an added token, an added token with a `when`
line after a new token, and a set.

Covered by: the replay. With mutant o applied (`r.start<r.stop` to
`r.start+1<r.stop` in `document.lsrk`), `check.sh test` fails 1 test.

## F4. Past 2^32 bytes the adapter panicked or refused where Rust answers

What changed:

- **No panics.** `must_fit` is gone. A count K reads as a word is a
  K refusal returned as a result; nothing in the adapter panics on a
  size.
- **Names and values go to K in parts** (`wide.lsrk`, 13 functions,
  7 exported). `role_key`, `token_index`, `EditNames::resolve` (a name
  longer than one part), `Declaration::set` (the value by its first 8
  bytes and its length) and `meta_word` take a field of any length.
  K keeps one match byte per role, token or declaration, and decides
  every answer itself. K now keeps only the first 1024 bytes of a
  refusal's words and counts the rest, as Rust's `bounded_words` cuts
  them, so a refusal that names a 4 GiB name is the same refusal.
- **Loans capped at one slice.** Scratch loans are `min(size, 2^32-1)`
  and grow on status 2; K refuses only when every loan is already at
  the cap. Before, a source of about 100 MB could be refused because
  `n + 40 * rows` passed 2^32 (R12 item 3).
- **Checked on real sizes.** The probe's `huge` stage builds fields of
  2^32 + 3 bytes and 2^31 + 1 quotes and compares Rust with the
  adapter on `role_key`, `token_index`, `resolve`, `set`, `meta_word`
  and a quoted `meta_word`: all six equal. The same entries are
  compared on every generated input with fields split into parts of
  1 to 11 bytes on odd iterations, so the in-parts code runs a million
  times per entry.

What remains, and why `edit.rs` is now `partial`: an operation list,
a source or an edited result that does not fit one K slice still
reaches K whole and is refused with `the edit exceeds the 32-bit
storage limit` where Rust answers. The probe prints one such case on
every run: `valid` of a `SetDial` whose value is 2^32 bytes gives
Rust's `forma-value-size` and K's `forma-edit`. Streaming the whole
job in parts was not attempted; it is recorded in `BLOCKERS.md` as a
language limit (no `u64`-length slice). `batch.rs` and `params.rs`
run inside the same job and share this remainder, and
`EditNames::parse` reads the design through the core parser as one
slice; their rows say so.

## F5. No stage could see an adapter that returns the Rust answer

`oracle/poison.rs` wraps every K binding the adapter uses. While it is
on, each answer K returns to the adapter is changed (a role id moved
by one, a refusal turned into acceptance, a text one byte short, a
parse turned into an error, and so on). For each of the 18 adapter
entries the probe compares that entry alone with Rust for 20,000
generated inputs and requires a difference: an entry that hands back
K's answer differs. It then builds the entry's control: the 14
entries whose Rust body takes the same arguments return that body's
answer (`crate::apply(src, op, vocab)` and so on); the four methods of
adapter types (`is_dial`, `set`, `parse`, `resolve`) answer with K's
answers unchanged. The probe requires every control to pass the
poisoned comparison, which is to say that the check fails on each.
Controls are generated from the adapter's own entry list, and the
probe asserts the list equals the set of controls.

Covered by: `evidence.json` `rung3.poisoned_entries` (18 entries, 18
differ, with the first differing input of each) and
`rung3.rust_answer_controls` (18 entries, 18 refused). The 18
early-return bypasses remain.

## F6. `resolve` allocated a buffer the size of the design per call

`forma_edit_resolve` now writes at most the first 1024 bytes of an
ambiguity or a refusal and counts the rest. The adapter lends a fixed
2048-byte buffer. This also removes a case where a design with many
duplicate declarations needed a message buffer above 2^32 bytes.

Covered by: the 1023-to-1024-byte ambiguity rows and the long-name
rows, replayed with heads of 1023, 1024 and full length.

## Mutation sweep

Every K file and the vectors changed, so all 11 implementation files
were swept again: `kmutate FILE --run 'python3
edit/oracle/check_edit.py mutate' --max 40 --seed 1 --jobs 2`. The run
command is the cheapest stage that refuses a fault: one release build
of the joined K with the replay, no Rust build, stopping at the first
failing test, so no separate `--fast` stage exists. The sweep table
records the compiler pin and one SHA-256 over the joined K, the
replay, the vectors and the scripts the command reads; `check.sh`
verifies that hash instead of rerunning the sweep, and fails when any
input has changed.

Two exploratory sweeps before the recorded one found real gaps, now
closed: the in-parts exports did not refuse short states or cut tables
in a K test, `forma_edit_lookup_done` and `forma_edit_resolve_done` did
not bound a name's length word before slicing (fixed in K), the
`dial:`/`token:` exact match had no case-variant vector,
`forma_edit_equivalent` had no test of unequal shapes or payload
lengths, and the 1024-byte boundary of the kept words had no head
that fills it exactly.

Recorded sweep (compiler `3214567e`, seed 1, 40 faults per file,
`oracle/mutation-audit.tsv`): 440 faults seeded, 420 refused, 20
survived. Per file, refused/seeded: roles 39/40, packet 39/40,
document 39/40, declarations 38/40, params 36/40, tokens 39/40, rename
36/40, batch 39/40, edit 40/40, loans 39/40, wide 36/40. Each of the 20
survivors has a row in `mutation-survivors.tsv` that says why no input
can tell it apart (unreachable allocator failure, an equivalent bound,
or a shape Rust refuses the same way). The table keeps 5 further rows
for faults that earlier seeds drew and this seed did not; they are
still equivalent at their current lines. Inputs hash `77d416e2…`,
table hash `8b4a41ea…`; `check.sh` refuses the record if either has
changed.

## Final check

`./edit/check.sh` on compiler `3214567e`, rustc 1.100.1, Homebrew
clang 22.1.8: passed, exit 0, 44 min 34 s, `failures: []` in
`evidence.json`.

- Vendored base: 17 files, all equal to base snapshot 007.
- Rung 1: Lean verification on native64 and wasm32, 788 functions,
  5,178 obligations approved, 4,720 residual on each target.
- Rung 2: 343 edit vectors, 3,716 guard vectors, 87 native vectors, 47
  cases; 244 replay tests passed on native-o3, native-asan-ubsan and
  pilot, 0 failed, 0 fuel exhausted; 244 tests passed under wasm32 in
  Node; 36 named faults all refused.
- Rung 3: the unmodified Rust suites through the adapter, compared by
  test name with the stock run: exact-forma 279 passed, 0 failed;
  contract-lower 205 passed, 3 ignored, 0 failed; plus 3 operand-limit
  tests on each side. 18 bypasses refused. Poisoned K answers: 18 of 18
  entries differ; the per-entry Rust-answer controls: 18 of 18 refused
  (14 entries by restoring the Rust body, 4 by leaving K unchanged).
  Generated comparison: 1,000,000 inputs per entry, 2,000,000 per batch
  entry. Past 2^32 bytes: role_key, token_index, resolve, set,
  meta_word and quoted meta_word agree with Rust. `valid` on a 4 GiB
  value still differs: K refuses with `forma-edit` "the edit exceeds
  the 32-bit storage limit", Rust with `forma-value-size`. That is the
  named remainder in `coverage.csv`.

## Other items from WORKAROUNDS ("What 31 reviews found most often")

1. R9 per entry: F5 above.
2. R13 by content: F1 above.
3. Growth capped at `u32::MAX`: F4 above.
4. Overflow follows `overflow-checks`: the edit K has no arithmetic
   whose Rust counterpart wraps; sizes are compared, not wrapped.
5. Signed zero from `f32::min`/`max`: the edit K has no floats.
6. Cached mutation results name their inputs: the sweep section.
7. The check can pass: the suite stages compare by test name with the
   stock control, as before.
