# Response to the independent values audit

The reviewer confirmed nine complete source files and one replayed
test file, all at rung 3. The audit identified two gaps in the tests.
The changes below preserve every earlier Rust observation.

## F1 · Retaining a Rust body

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

## F2 · Guards missing from the fixed replay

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

## Projection sizes and ownership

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
the shared base directory with snapshot 006, including its nested file.

## Verification

The full clean-archive run used compiler 335a4d45 on macOS arm64.
The [evidence](evidence.json) records 2,910 vector rows, 22 separate
observations, 285 tests on all three native test arms and Wasm,
205 active crate tests, 25 dependent tests, all 64 runtime bypasses
refused and 24 million matching generated comparisons. All 24 directed
edits failed. Seed 41 rejected 50 of 51 changes. The [wider
run](mutation-audit.json) rejected 671 of 680. Every survivor has a
reason in the ledger. Neither sample timed out.
