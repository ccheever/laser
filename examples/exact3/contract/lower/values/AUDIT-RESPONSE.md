# Independent audit responses for contract lowering values

## Review of eb54ecb5e5 on December 15

The reviewer confirmed nine complete source files and one replayed
test file at rung 3. No K and Rust answer differed in that review.
The new fixed capture keeps all 2,910 earlier observations, adds the
157 cases in the report and includes seven additional controls. The
Update 7 sweep added 31 style rows, for 3,105 in all.

### F1 · Closing parenthesis after a role

Removing `c==41` from the separators in `cl_edits_role_hint` survived
the old focused replay. [The Rust capture](oracle/edit_cases.rs) now
includes `-exact-label)` (no edit) and `(-exact-tint)` (replace only the
role with `AccentColor`). The related `-exact-tint(` is a function
name and receives no edit. Bare names, an extra character after the
closing delimiter and a second closing-delimiter example exercise
the boundary in both directions. Replay checks the lead, clause and
shifted replacement. Directed fault 0 now fails three role tests.

### F2 · Length of the Apple system prefix

Changing the prefix offset from 14 to 13 also survived the old
replay. The alias `-apple-system-label` needs no edit. In contrast,
`-apple-system-accentcolor` needs the spelling `AccentColor` after
the full prefix is removed. Other controls include the prefix alone,
its 13-byte predecessor, a one-byte suffix and uppercase input.
Directed fault 1 now fails two role tests. Both focused controls
passed before and after the additions. The new [generated comparison](oracle/adapter/generated.rs)
varies parentheses, commas, whitespace, aliases, non-aliases and
colour context independently while preserving the previous generator.

### F3 · An installed adapter can discard the K answer

I reproduced the reviewer's adapter that calls K and returns Rust's
original `target_literal`. I also tried a Rust fallback on one string
absent from the fixed corpus. Both passed the old name check.

[The reviewed digests](oracle/adapter/installed.sha256) now cover every
file changed or added by the original installer, including support
modules. [The check](oracle/adapter/bypass.py) verifies the installed
source before adding probes. It requires the name check to recognise
the call in both mutants and the independent digest check to reject
each mutated file. Both scratch installations now fail on `values.rs`.
Restoring a Rust body without calling K must also produce the exact
missing binding. The runtime bypass tests remain independent of these
source checks. In a compiled scratch test, both implementations matched
all 67 target vectors. Skipping the ABI changed 60 direct answers and
zero answers in the version that ignored the result. Digests detect changes even outside the vectors. They
require review when the adapter changes and cannot establish the
correctness of a newly approved implementation on their own.

### Additional overflow boundary

The mutation tool spells an inclusive loop bound as `..<=`, which K
rejects. [The driver](oracle/mutate.py) now expresses that change as
one more iteration in valid K. Doing so exposed an accepted mutation
at overflow.lsrk line 123. The extra computed pair landed in unused
space. [The replay](oracle/overflow_replay.lsrk) repeats every
single-node attribute with exactly two words per pair buffer, checks
the same answer and catches that extra write.

### Per-entry adapter controls

A lesson added to WORKAROUNDS.md after this review asks for one
control per adapter entry, generated from the entry list. The check
now builds two installed-source mutants for each of the 66 manifest
entries. The first routes every call of that entry to a Rust body and
must fail the binding check with exactly that entry missing. The
second also leaves a dead mention of the K call, so the textual check
passes, and the reviewed digests must refuse it. All 132 are refused
before any build. The runtime stage still skips each of the 64 ABI
functions in its own process and requires a changed answer. That is
the per-entry behavioural control: an entry whose K answer is
discarded would survive it.

### A fresh sweep on Update 7

The default 40-fault sample ran again for all 17 K files on compiler
3214567e instead of reusing the 335a4d45 results. It found one
unguarded line that the retained result had refused, because the
driver began translating inclusive loop bounds into valid K after that
result was recorded. With one more iteration, the side-family loop in
style_syntax.lsrk line 8 calls `eq_at` past the 40-byte table and
traps. No vector passed four rows outside the ten families. Thirty-one
Rust rows now pass reversed families, three-row prefixes, five-row
extensions and four unrelated rows. That mutant and the same change to
the seven-pair loop both fail on them. A rerun of style_syntax on the
new vectors refused 39 of 40, and the survivor is the ledgered rank
equivalent. [mutation-audit.json](mutation-audit.json) holds the
result: 671 of 680 refused, nine ledgered equivalents, no unexpected
survivor, and every module measured on 3214567e.

### Reproduction under Update 7

The test gate validates version 2 JSON from `laser test`: the requested
entry, every declared test, all three arms, completion and exit status.
An invalidated entry cannot count as a refused directed fault. The two
new seeds and the earlier 24 run in the default check. The seed-41
sample of three faults per file measures again each file whose input
hash changed. These are edits, format, overflow and style_syntax. The
other 13 keep their 335a4d45 result, as STEER allows. The fresh
40-fault sweep above covers all 17 on the current compiler. All 19
shared base files equal snapshot 007. The counts of the final run
are in REPORT.md and [evidence.json](evidence.json).

## Earlier review of f96717252

### F1 · Retaining a Rust body

The old check derived the bypass list from the code it was checking.
Deleting the installer replacement for `target_literal` reduced the
list from 64 names to 63 without failing the run.

[The manifest](oracle/adapter/required-bindings.txt) now fixes 66
file and function pairs across ten installed modules. Those pairs
cover 64 distinct ABI functions. The check compares their union with
the K exports, excluding only `cl_box_literal` and `cl_values_words`,
which K calls internally. Before adding test probes, it checks each
installed module against its own set. An omitted installer replacement
now fails with `values.rs` missing `cl_values_target_literal`.

[The negative control](oracle/adapter/bypass.py) puts the original
Rust body back in a copy of the installed file and requires that exact
failure. I also removed the replacement from a scratch installer and
observed the same failure. In a second scratch test I removed each of
the 66 module and binding pairs in turn from a copy of the installed
text. Each omission produced the expected one-pair error. A separate
runtime control runs the original
observers against the adapter, then skips each required ABI function
in a fresh process. Each skip must be reached and spoil an answer or
fail the test. Both stock suites must reach prop validation. The
manifest checks placement. The runtime controls check observable use.

### F2 · Guards missing from the fixed replay

I ran the audit edits against the preceding replay. All three survived,
as did removal of the metric kind guard. Each unmodified control passed.
I captured 22 additional observations from the pinned Rust implementation
and added a direct K check. The four edited programs then failed their
focused tests. All four are also directed faults in the default check.

| Audit edit | Tests that distinguish the outcomes |
|---|---|
| m11 uses the raw final byte for a percentage | [Style guards](oracle/guard_cases.rs) exercise `text-indent` with `10% `, `shape-margin` with `5% ` and `column-width` with `50%\t`. Each has a plain percentage and a padded pixel control. The comparison includes the diagnostic. |
| m12 substitutes the next style ID for perspective | [Containing blocks](oracle/position_cases.rs) check `perspective` and `perspective-origin` with `visible`, `none`, `x` and `hidden`. Only perspective with the last two values creates a containing block. |
| m14 drops the optional minus sign | [Edit cases](oracle/edit_cases.rs) include quoted `-0`, padded `-0.0`, a bare minus, `--0` and `+0` on line-height alongside the previous unsigned zero. |
| m7 drops the expression kind | [Direct metric checks](oracle/limits.lsrk) keep a schema metric in the byte slice and switch between a string and a non-string kind. The Rust adapter normally lends empty text for the latter. |

The remaining accepted edit, m6, cannot change the trim result. The
left scan has already exhausted every leading space, so a remaining
single byte cannot be a trailing space. The [survivor ledger](mutation-survivors.tsv)
also records the equivalents from both kmutate samples. The audit's
m8 is ill-typed. The replacement m13 is covered by the shift limit test.

### Projection sizes and ownership

The reviewer inferred a panic when concatenated attribute text crosses
the u32 byte range. I reproduced the previous checked conversion failure
with a length-only byte sink and a borrowing iterator. The iterator lends
a 1 MiB literal 4,097 times, followed by an overflow declaration. The old
projection copied all repetitions into one byte vector. [Stream](oracle/adapter/stream.rs)
now shares ranges by content for large strings and after the first
64 KiB of text. It preserves the fixed prefix, every expression node
and every attribute ordinal. K still chooses the axes and scroll flags.

[The generated comparison](oracle/adapter/generated.rs) uses the actual
Rust iterator and native K library. It compares all pairs and three
queries across 4,296,015,881 logical literal bytes, then checks interior
UTF-8 ranges in a repeated two-axis value. The first case now fits in
1,048,627 bytes of projected text. This establishes the repeated-input
case. A single slice, the distinct text remaining after sharing, and
the node array must each fit the shared u32 ABI. A larger physical pool
can still exceed that interface. No multi-gigabyte allocation was made.

The audit found no retained implementation, storage or callback in the
ten files that needed moving to K. Producer replies and the lifetime of
lent syntax remain as described in [NOTES.md](NOTES.md). No private base
copy exists. The default and Rust-free runs compare all 19 K files in
the shared base directory with snapshot 007, including its nested file.
