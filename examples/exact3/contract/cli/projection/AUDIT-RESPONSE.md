# Projection audit response

The audit confirmed all four rows at rung 2. Its added inputs agreed
with Rust. The changes here strengthen the comparisons and preserve the
production K and Rust adapter. [Coverage](coverage.csv) remains three
complete source files and one replayed Rust test file.

## F1. Each-item projection

[The harness](oracle/probes.rs) compiles the two loops from the audit.
Rust observes no ID on the column, no ID for the two-element subject
and `c` for the singleton. A second plan replaces the singleton subject
with a zero-item list. [The recorded plans](oracle/plans.tsv) include
the binding values and test IDs. They replay under three K builds and
through the production wasm ABI. M13 published a six-byte string value
for the two-element subject where Rust returned no value. The new
assertion rejected it.

## F2. Depth, call count and fuel

The earlier limits ran in the timing and combined-test stages. The
audit host stopped before those stages. The first `./harvest` now runs
all [40 cases](oracle/limits.tsv), including both settled and unsettled
derives. It records the plan, code range, view, Rust alias and encoded
Rust value. The wasm runner consumes those records without requiring
the native test linker. Six additional cases end in a literal without
a prop callback to isolate depth 63, 64 and 65. The two modes of a
binary tree exercise 65,535, 65,536 and 65,537 calls. [K tests](oracle/limits.lsrk)
also exercise these boundaries directly.

The control accepted all 40. M07 and M08 lost a valid two-byte value
at the exact allowance. M12 lost the valid result at depth 64. A
separate settled-depth change also failed.

## F3. Slot regions, name suffixes and alias hops

Four new plans vary the slot of a mounted component. An absent slot
and an unrelated region leave the node visible. Both the matching arm
and a different arm in the same region hide it. M05 made enumeration
exceed the exact Rust output length. [Three alias vectors](oracle/aliases.tsv)
distinguish `scope::`, `scope::x` and `scope:`. M04 dropped the valid
empty suffix. The limit records exercise 319, 320 and 321 forwarding
links. M06 refused the valid 320-link path.

Run `python3 oracle/faults.py` in this directory to rebuild the clean
control and eight individual mutants. Every mutant must build and then
fail a wasm assertion. A build failure cannot satisfy the check.

## F4. Returning Rust's answer

[The test binding](oracle/link.py) records the writer, destination
address and length after a successful native call. [The comparison](oracle/writers.rs)
clears the observation before each adapter invocation. It requires
the returned string to own that destination and have the published
length. It also calls K directly into an independent exact-sized buffer
and checks every byte against Rust. The fixed run made 117 plain and
75 authored comparisons. The generated run made one million per writer.

[The fault build](oracle/bypass.py) substitutes each original Rust
writer separately. Both the fixed and generated runs failed on each
substitution with a missing K publication. The existing 16 native and
16 wasm early-return controls also failed as required. Cargo still
uses the original generated bindings.

## F5. Test linking and compiler pin

[The native probe](oracle/linker.py) first links a trivial C program
with the linker selected by Laser. Only the reported architecture
error in libSystem.tbd triggers a second probe with clang's default
linker. If that succeeds, the native test driver removes only the
linker selection. It keeps O3, sanitizers and Pilot. Other errors
remain fatal. Both paths passed a smoke test here. This machine has
lld 22, so the actual lld 21 failure remains unreplicated.

The clean run used lld. The check now requires a complete update 7
entry for every named test file and a passed status for every test.
[The main evidence](evidence.json), [bench](oracle/bench.json) and
[combined declaration evidence](oracle/joint.json) record their pins.
Both production targets gained two approved sites. The remaining
1,086 sites have runtime checks.

## Other observations

The four vendored base files already matched snapshot 007. Corrected
the label and made the check verify it alongside every file's bytes.
No serde, host IO or parser logic was added to the production adapter.
Rust owns the grammar that consumes the K lexer's tokens. The
published CLI schema limits an individual loan to u32 length. The
audit's inferred case above that size remains outside the measured
range. No claim is made about allocating a larger loan.

## Additional mutation findings

The larger seed-1 sample changed 20 sites each in alias, evaluator
and resolved_use. I stopped the first driver after it identified
eight survivors. Five needed new tests. The repeated checks use the
following cases.

- A List cannot unwrap Some. A Match binding cannot unwrap a List.
  Two additional Rust alias records exercise both mismatches.
- A two-word view has no arm count. Alias lookup must return −2.
- The first of two prop reads succeeds. A missing name or missing
  second argument must return unknown, without reusing the first
  result.
- A one-field boolean record succeeds. A missing type ID returns
  unknown.
- Enumeration refuses a missing component definition and a missing
  arm independently.

The [wasm checks](oracle/wasm.js) and [K loan tests](oracle/limits.lsrk)
cover malformed storage. Such storage is outside Rust plan admission.
The three equivalent changes and the earlier writer change are
explained in [the ledger](mutation-survivors.tsv). The five unchanged
writer files keep their [previous sweep and compiler pin](oracle/writer-sweep.json)
as required by update 7. The new adapter substitution checks run
independently of that sweep.

The rerun on 3214567e rejected 57 of 60 changes. The retained writer
sample on 335a4d45 rejected 49 of 50. The four survivors in the ledger
preserve the answer. The independent set of eight targeted rebuilds
rejected every fault, including all six survivors reported by the auditor.

## Integration status

The full driver exited 1. The declaration tests passed 41 of 41 with
both the projection adapter and the combined K lexer and writers.
The unfiltered suite recorded 117 named failures for the adapter and
116 for Rust. Both overflowed the same small stack. Only the adapter
failed `compile_cost` in this run. The [repeat measurements](research.md#notes-instruction-budget)
show this check can fail in either workspace. The full engine suite
stopped on a missing clipboard field in an unchanged fixture.
[Coverage](coverage.csv) stays at rung 2.
