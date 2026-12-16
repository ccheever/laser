# Second independent audit response

The review confirmed control_roles.rs and theme/inherit.rs at rung 3
and found no differing production answer. The first audit response is
preserved in commit 0fa380faff. The current [ledger](coverage.csv)
keeps theme/rows.rs partial.

## F1 · Control branches

[The Rust harvest](oracle/controls.rs) now records both sides of each
decision. The first record for each element compares the diagnostic
ID, declaration span and full text. The next compares ordered attribute
identities. Ordinals in this table start at zero.

| Fault | Paired records | What distinguishes the answers | First generated failure |
|---|---|---|---:|
| M01 | 573–576 | A bare none arm keeps one warning. Two string spellings of none suppress it. | 0 |
| M02 | 577–584 | Simultaneous value and start select a bar. Start alone or with false value selects the spinner on macOS. | 2 |
| M06 | 585–592 | U+0085, ASCII space and U+00A0 split Cold and Hot. U+200B keeps them together. | 8 |
| M11 | 597–600 | Swapping distinct AccentColor entries changes the chosen span to the new first entry. | 5 |
| M15 | 593–596 | Accent-Color leaves the role span in force. Lowercase accent-color selects the local span. | 6 |
| Sweep line 75 | 601–604 | A title named Hot cannot expand the Hot style. A class can. | 12 |
| Sweep line 130 | 605–610 | The ternary marker contributes no color. The actual arms determine whether to keep the declaration or use the authored span. | 14 |

[The permanent fault checks](oracle/seeds.py) alter each call path
independently. Each replay must return false on Pilot and both native
arms. [The generator](oracle/generated.rs) reserves 16 of every 64
ordinals for these decisions and keeps the remaining combinations.
The full differential counts each shape. For a separate generator
check I exposed the seven altered call paths in one scratch library,
selected one at a time in its Rust bindings and ran the first 16
generated samples at seed 71. The original passed. Each mutant
failed an answer assertion at the ordinal shown above. No mutant
needed a million-input run or a rebuild of the integrated tests.

M03 and M05 have [schema-specific proofs](mutation-survivors.tsv).
The check verifies the 19-row controls table, the enabled control
mask for disabled variants (2133), the Field exception at row 13 and
a SHA-256 over all names, parameters, host cells and explanations.
This comparison runs during the Rust check. A standalone K build
still needs no Rust sources.

## F2 · Join identity

The prior digest described an earlier integration tree. The new
[evidence](evidence.json) comes from an immutable archive with the
current shared syntax, row check and catalog services, plus the new
font class selector. The check verifies the compiler, join, both
test programs and Rust records before publication. The parent
assembly has a separate [joined report](joined.json). The measured
counts and archive check are in [REPORT.md](REPORT.md).

## F3 · Mutation evidence

The four refreshed files use the installed compiler pin in
[sweep-pins.json](oracle/sweep-pins.json). The [runner](oracle/sweep.sh)
uses seed 71, 40 faults and two jobs. The fast stage builds a trimmed
Wasm replay in the mutated copy and compares against committed Rust
answers. The other stage also requires native and Pilot parity.
The unmodified copy must pass both stages.

[Recorded mode](oracle/samples.py) requires all four current input
digests. It verifies source, compiler pin, scripts, selected Rust
records, replay program, full join, group vendor files and shared
records. It verifies the TSV bytes, sites and equivalence reasons.
The other 14 files retain their eight-fault results under their own
pins in a separate archive. A failed match cannot move a current
entry into the archive.

The final sweeps refused 40 of 40 control mutations, 38 of 40
diagnostics mutations, 39 of 40 inheritance mutations and 39 of 40
retention mutations. The four equivalent changes are listed by
source line in the [survivor ledger](mutation-survivors.tsv).
The final run recorded no kmutate timeouts. Its VM timer rejected
the infinite scan at inherit.lsrk line 76.

I also tested recorded mode against five separate changes in scratch.
It rejected a zeroed control input digest, a changed inheritance
pin, an altered diagnostics result digest, a replaced Wasm runner
and a vector with U+0085 changed to ASCII space. The unmodified
manifest passed before and after the full check.

## Partial work and limits

The adapter now sends all attribute names and syntax kinds to
[cl_rows_font_class](retention.lsrk). K handles the first exact
class match, the absence and refusal cases, and dispatch to a single
or paired lookup. The generated differential observes the original
class provider's requests and checks the selected ordinal. The
conditional class constructor, live scan, type and shape roots,
Forma checker and profiles, quiet binding, style and font services
and file observations remain with their Rust owners.

The review also identified a potential u32 overflow for an enormous
view. That remains an open [projection limit](BLOCKERS.md#very-large-view-projections).
No multi-gigabyte view was allocated. The reviewer's earlier quadratic
span lookup and positional switch findings remain covered.
