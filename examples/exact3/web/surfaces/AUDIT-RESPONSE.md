# Web surfaces audit response

This section records the earlier audit at commit 9f367ca4e8. Its
evidence.json is preserved there. See [research.md](research.md) for
the later ownership and packed-input trials. The five assignments still comprise one
complete source row, three partial source rows and one partial test row.
The independent review confirmed the publication algorithm. Every
production K file is unchanged in this round.

## F1 and F2 — missing boundary inputs

The reference now emits five additional style-hoisting results and
twelve block-extraction results in [publish.tsv](oracle/publish.tsv).
The earlier 46 rows remain byte-identical. The block oracle uses the
private Rust extractor and the script predicate from the pinned source.
It compares the digest bytes and the number of digests even on HTML
fragments that publication skips for lack of a closing head element.

| Mutant | Input that distinguishes it | Other side |
|---|---|---|
| M1, remove form feed | `<head></head><p\x0cstyle='a:b'\x0cclass='z'>` hoists and retains class z | Vertical tab does not separate attributes |
| M6, remove the empty rules guard | `<head></head><p>` remains unchanged | A nonempty style emits a rule |
| M8, remove carriage return | Both `<script\r>` and `<style\r>` admit body x | Vertical tab and form feed fail this tag check |
| M10, search for src without equals | `<script data-src>x</script>` hashes x, as does a bare src | Both src= and data-src= suppress the hash |

I repeated M1, M6, M8 and M10 separately in private copies. All four
compiled and the test executable exited 1 in each. The unchanged
control passed 425 tests with the Rust tree unset. The generated
grammars also include the new separators and script attributes.

## F3 — mutation scope

`./check.sh mutant` starts with a fast native replay. A failure stops
that copy. Success continues through the same code as
`./check.sh differential`, including rebuilding the reference, checking
the committed vectors, the three Laser test arms, Wasm when available,
seeded faults, eight million generated comparisons, a million publication
documents, adapter probes and the lead join. The join sees the copy's
own sources. The unmodified Cargo integration suites remain a separate
gate in the default check. They have baseline failures, so using their
exit code to reject mutants would also reject the unmodified control.

The [per-file record](audit-update7.json) retains the earlier pins and
replay-only results for the seven unchanged files. The two files with
new vectors were swept on 3214567e. Both unchanged copies passed.
Of 40 changes in attach, 38 were refused. The two survivors at lines
51 and 192 are the fixed-module bounds explained in
[mutation-survivors.tsv](mutation-survivors.tsv).

I stopped the first hoist sweep after a changed loop stopped advancing.
The repeat rejected 40 of 40, including two nonterminating probes recorded
in scratch/replay-timeouts.log. At line 33 the mutant cannot break at a
closing delimiter. At line 35 it cannot consume a key. The native replay
has a 15-second bound. Neither run reached kmutate's outer hour limit.
These two refusals measure nontermination.

## F4 — publication heap

I ran the old adapter on a 1,073,741,824-byte binary asset plus an HTML
document. The call returned `Err("OverflowTrap")` before K could publish.
The old allocation multiplied the entire packed input by four. Heap
and scratch capacities now grow separately, saturating at u32::MAX.
The caller drops the packed input before materializing the output map.

[large.rs](oracle/large.rs) compares every path and byte of this map
with Rust, including nonzero bytes at the start, middle and end of the
asset. A second case exceeds the initial workspace by one byte and
requires a retry. Arithmetic checks cover capacities just below and
above the final doubling threshold and at the maximum. The ABI still
requires each slice, including the append-only draft, to fit in u32.

## F5 — clean checkout

The check accepts paths from the environment and creates output and cache
directories when absent. Full and differential evidence and mutation
reports go to scratch. The reference compares its regenerated answers to
the committed vectors without writing to them. The update 7 runner
requires a complete entry for the requested path, including on the
intentionally failing seeded run. No vendored module needed a refresh.
Each join checked the nine copies against base snapshot 007.

## Verification on 3214567e

The [full run](evidence.json) verified 425 tests on optimized native,
ASan/UBSan, Pilot and Wasm. All eight generated entries agreed with Rust
on a million inputs each. All 1,000 batches of 1,000 documents, the
large publication and retry, and the eight bypass checks passed. The
check left tracked files untouched. I copied the scratch evidence here
after inspecting it.

The integrated web suite still exited 101 with 1,041 passed, 43 failed
and 250 ignored. The check exited 1. Unmodified Rust reproduced the
same 43 failures at the same panic locations. Only two normalized
messages differed, both browser subprocess logs. Both dependent suites
passed, with 40 and seven tests respectively. Rung 3 remains open.
