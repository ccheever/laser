# Response to the second independent expressions audit

The reviewer found no wrong result in 35 edge inputs and refused all
13 of their mutations. There was no new failing Rust answer to add.
The changes address stale sources, reproducibility, adapter controls
and the remaining expression work. The first response follows below.

## F1 — syntax snapshot

I reproduced the assertion at oracle/services.py:14. The private
document now matches contract/syntax/shared/document.lsrk, including
the expanded tree rows from bac767296b. The byte comparison remains.
All seven base modules matched snapshot 007. No file in this group
was on the stale base list. The K-only and full checks now exercise
the refreshed module. Both pass 104 replay and 16 service tests,
with 5,110 sites certified and 2,386 residual checks on 3214567e.

## F2 — current mutation evidence

The old manifest named 335a4d45 and did not cover the join. The
replacement hashes 92 inputs and 24 assembled modules. These include
the lead's shared K, foundation, Plan, num, base, vectors, tests, fault
injection, join and driver scripts. It checks the full compiler pin
against the running tool and hashes the pin. Evidence also records
the actual compiler binary digest. The full check requires the exact
sample set and a matching explanation for every surviving edit.

I reran the 22 retained samples on 3214567e, plus both visits samples
because the staged syntax changed. For each file I used the original
four-edit sample and the 40-edit default sample in separate kmutate
passes with two jobs. The fast command runs the relevant K tests first.
The complete K comparison runs only on edits the first stage accepts.
Results and line-level edits are in oracle/prior-mutations.json.
See mutation-survivors.tsv for the eight equivalent edits.

## F3 — a split implementation

I re-seeded the original shape fault in a disposable copy. The crate
called K, discarded both count and IDs, then ran the Rust loops. The
normal public answers matched. The check stopped with
`AssertionError: ('crate', 'bypass survived', 'cl_declare_shapes')`.

The new check
also records every binding call between output boundaries in the
public example. It changes one binding's answer for one record at a
time. Each record that calls K must have a visible dependency and the
set of bindings must equal oracle/adapter/entries.txt. The check
compares the call counts and the result of each substitution against
oracle/adapter/case-probes.tsv. A missing call also changes this matrix.

Of the 285 public example records, 219 invoke the projected crate.
All 219 respond to a substitution. The other 66 supply reference
assembly or decoder outputs and contribute no adapter evidence.
There are 3,656 calls across 1,260 record and binding pairs. The
first bypass changes 1,001. Another 114 respond only to the second
substitution. For example, returning one exposes a skipped empty
argument list whose real count was zero. The other 145 pairs have
observable calls only. The test cannot prove that every intermediate
result affects its caller or establish behavior on untested inputs.

A separate faulty example calls K for every command, ignores the
answer for share and returns the pinned Rust implementation's answer
only there. Its normal output matches. The old whole-entry bypass still
changes its output through other commands. The new probe distinguishes
all 11 share inputs individually. Neither this example nor the public
one has direct access to the generated bindings. The two corrupted
Code offsets and the original mixed control are separate checks.

## F4 — num records and f32 literals

The standalone join now reads a byte-identical upstream records file,
including NumAction. The parent join resolves its own prefix once.
The check guards both relationships. The two literals belong to
num_float mode 6, which expressions do not request. The full check
now calls the real num_debug entry for both thresholds, their adjacent
f32 values and both signs. All 12 strings match Rust Debug.

## F5 — scope of the rows

The five source rows at rung 3 describe their group interface. The
reviewer confirmed four this round. The statement row relies on the
prior review, mutant L and the passing suites. It did not get another
line-by-line review. Open assertion sides, statement arguments and
enum payloads still depend on the partial expr.rs visitor. K now also
emits fragments for the additional open operations in coverage.csv.
Rust still provides the checked services, open traversal and persistent
builder. The pool measurement and the remaining u32 projection limit
are in research.md and BLOCKERS.md. No row was promoted.

## F6 — a bare compiler name

I reproduced FileNotFoundError with the wrapper and bare rustc.
The wrapper uses execvp to search PATH. The clean full run explicitly
sets RUSTC=rustc. Cargo reports the example paths in its JSON output.
The normal, dependent and ignored operand suites run through the
same adapter. See REPORT.md for the counts and evidence.json for
the commands and entry sets.

---

# Response to the first independent expressions audit

The review confirmed the seven assigned rows. Its 64 edge cases and
three million generated comparisons found no differing Rust result.
The changes below address the gaps in what our checks could establish.

## F1 — distinguish the live adapter from example controls

The old capture included a second shape implementation and direct calls
to the bindings. Its 60 bypass failures covered that combined executable.
They could hide a crate that called K and then ignored its answer.

The check now builds two Cargo examples in the disposable workspace.
Only expressions_harvest is given the example binding. The new
expressions_live executable excludes the private controls, shape recorder
and projection. It compares the public portion of the harvest with the
stock Rust capture, then checks the same public API fixtures compiled
against unmodified Rust. Comparisons include complete encoded plans,
mapped write locations and the invalid sort direction diagnostic.
An unused shape before an accessed record tests both its interned
field and the downstream type ordinal.

The crate run requires the entry set in oracle/adapter/entries.txt.
Each entry must change an answer or fail the process when bypassed alone.
The budget and collection width probes substitute refusals because zero
means success. The other probes return defaults. All three Cargo suite
traces must be subsets of the independently tested crate calls.
The old combined probes still run separately. Their additional entry
cl_expr_reads_write is called internally by K's cl_expr_write_scan and
has a direct control only. See rung3.probes.crate in evidence.json.

I repeated the reviewer's fault in scratch. I kept the binding call in
the crate's declare_shapes, discarded its return count and IDs, and
appended the reference implementation's two loops and is_module_call.
The normal public capture still matched. The bypass then stopped with
`AssertionError: ('crate', 'bypass survived', 'cl_declare_shapes')`.
The original adapter passed the same check. The published check retains
the unused-shape input and the per-entry bypass requirement.

## F2 — defensive refusals

* M10 now fails test_cl_expressions_static_duplicate_binding. The same
  requested name occurs once at either end of a valid projection, then
  twice around a longer prefix match. Refusal preserves the cache even
  when the caller requested initialization.
* M15 now fails test_cl_expressions_static_load_boundary. The last valid
  derive ID emits a two-word load. The absent ID refuses without changing
  the tape. One available word requests capacity first.

Each edit failed exactly its new test in an isolated run, with 100 of
101 passing. Both edits are permanent negative tests in the full check.
The other 14 independent edits already failed the reviewer's replay.

## F3 — scope of the result

The five complete source rows and the replayed operand suite describe
the group interface. Open assertion sides, statement arguments and enum
payloads call the partially ported typed expression visitor. The ledger
names those dependencies. Compiler update 6 permits borrowing storage
and direct K function parameters. It does not supply a checked generation,
lexical occurrence mapping or the type inference producer. The remaining
entry requirements and a runnable example are in BLOCKERS.md.

After the audit fixes, cl_expr_callback_scope took over layout, local
reservations, Map and Filter selection and sortBy instructions around a
typed arrow. The checked body still runs through the partial Rust visitor.
The twelve layout vectors, callback limit tests and live nested plans
exercise this boundary. Both bypass sets now require the new entry.

## Reproduction for the first review

At the time the full check ran kmutate directly. Use `./check.sh mutate`
for that step with the current driver. Run `./check.sh full` to verify
the manifest, regenerate Rust outputs, run three-arm and Wasm tests,
inject targeted faults and exercise the Cargo examples and suites. The K-only run needs
no RUST_TREE. This group has no private base fork. Its seven shared
modules matched snapshot 006 at audit time and now match 007 byte for byte. The audit stopped part
of its Linux mutation run early. REPORT.md records the local run separately.
