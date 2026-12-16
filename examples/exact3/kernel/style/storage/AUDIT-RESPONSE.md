# Storage audit response

This records the earlier audit. The current [group ledger](coverage.csv)
and [ownership notes](NOTES.md) supersede the ledger and adapter details below.

The reviewer ran integration revision `31a620780c`. All 84 independent
edge cases matched. The three failures prevented the reviewer from
reproducing the integrated tests. This branch merges that revision
with the storage changes in `a2d48a5d56` and adds the checks below.
The review found no wrong result to reproduce.

## Clean rerun

The full `storage/check.sh` exited zero in 25 min 14 s from an archive
without Git metadata. The three K modes and Wasm passed 332 foundation
and 30 focused tests. The two suites refused 243 and 50 seeded changes,
including all nine non-equivalent reviewer mutations. The joined
fixture passed 46 tests. The production join had 8,367 Lean approvals
and 3,856 residual sites on each target. With RUST_TREE unset the K
join, native library and Wasm were byte-identical to the integrated
build. All 3,073 direct Wasm calls passed.

## F1. The sweep manifest rejected the integration tree

The current [manifest](oracle/sweep-inputs.json) records the actual
lead sources, including `oracle/check.py` at `7fcaf398…` and
`oracle/shared.py` at `15c81265…`. It also binds the eight K modules,
the linked relative source, test fixtures, runner, focused selector,
mutation lists and vendor content. The group checks the compiler pin
against the executable, verifies the manifest before harvesting and
compares its hash again at collection. In a separate scratch copy,
restoring only the two audited hash entries caused the original failure.

```text
ValueError: Check sweep applicability after changes to ['oracle/check.py', 'oracle/shared.py']
```

The [fast replay](oracle/fast.py) now supports all eight storage
modules. It selects affected tests and their dependencies from the
normal fixtures in the mutation copy. I reran the [group sweeps](oracle/sweeps.tsv)
on this runner with two jobs and at most 40 faults per file. Of 300
seeded faults, 297 were refused and none timed out. The three survivors
are equivalent on all reachable inputs. The [explanations](mutation-survivors.tsv)
cover the preceding patch branch, the subsequent snapshot length guard
and the cardinality bound on a strictly increasing list of row IDs.

The [lead's inventory](../oracle/sweeps.tsv) covers the K files behind
the eight complete rows. The collector checks the 15 directly named
K paths against that inventory and records their current source hashes
and the lead's original counts separately. Those are historical counts,
including data-only files and timeouts. They earn no new sweep credit.
The shared files and their fixtures are unchanged by this group. The
normal check reruns their permanent negative tests.

## F2. The foundations replay lacked the relative provider

[Foundations](oracle/foundations.py) now joins the lead's
`shared/linked/relative.lsrk`. It supplies `ks_relative_copy`,
`ks_relative_equal`, `ks_style_props_pixels` and
`ks_style_props_set_resolved`. The stock harvest, three-arm replay,
Wasm and integrated example use the same 244 relative records. The
collector checks the count against the integrated run. The new
storage continuation further compares converted scalar values in K.

## F3. The environment callers and calc provider disagreed

The failure was E0061 in env.rs and cells.rs. The installed calc
provider takes a single node. [The overlay](oracle/overlay.py) adjusts
only the two old calls in the disposable integration workspace, after
all writers install. It checks for the one-argument declaration first
and records actual edits in `setup.flattened_callers`. Once the callers
agree, no edit is needed. The storage group has no write access to
sibling overlays under the assignment. [Notes for the lead](NOTES.md)
give the two changes and the late binding for resolved writes.

## G1. Ownership of the coverage rows and generator work

The lead selects [the root table](../coverage.csv) for storage in
`oracle/groups.py` and `oracle/shared.py`. I removed the duplicate rows
from the local CSV. Its header stays because the root check also opens
every writer's CSV. [The collector](oracle/ledger.py) checks for exactly
one entry per assigned path across all group tables. Reinserting a
second copy in scratch raised `duplicate coverage` on kernel/style/build.rs.
Line totals use the pinned file's newline count, which is one lower per
file than the root table's count including the last empty segment.

* **build/validate.rs** generates Rust source. K emits the entire
  method through `ks_write_validate_domain`. The generated schema is
  compared byte for byte with stock, including this method. In the
  forwarded module the adapter replaces that method with
  [domain.inc](oracle/domain.inc). K selects masked rules, their order
  and the first failure. The finite check and typed predicates are
  delegated to their owners. Rust constructs the typed error. Runtime
  ownership belongs to the partial src/generated.rs row.
* **build/codec.rs** receives typed defaults in the generator example.
  There `default_input.rs` uses serde_json accessors to project the
  existing Value into tags, string bytes and binary64 words. This example
  alone does not establish JSON reading. The actual build entry
  [main.rs](../oracle/adapter/main.rs) reads the file and passes its
  original bytes to `raw_generate`, which calls `ks_build_schema`.
  [build_input.lsrk](../build_input.lsrk) calls `sc_compile`,
  `ks_input_values`, `ks_input_number` and `base_read_number` for scalar
  and array defaults before `ks_generate`. K parses these numbers in
  the raw build. Schema diagnostics and image limits remain under the
  partial build.rs row. The check requires skipped-call failures for
  both `ks_build_schema` and `ks_schema_default`, plus `ks_codec_emit`.
* **build/cold.rs and build/rare.rs** share `ks_emit_storage`. The
  generator vectors, raw schema output comparison and skipped-call
  check exercise these emitters. **src/error.rs** has 874 error vectors
  plus 81 equality records. The collector requires observed failures
  for skips of debug, format and equality. It also checks calls for
  position tries, ratios, viewport parsing and the selected basis.

## G2. Signed-zero tie behavior

[The Rust probe](oracle/zero_probe.rs) runs both orders of the two
signs and both equal-sign pairs. The K ABI receives the compile-target
flag and the operands. [The comparison](oracle/zeros.py) checks all
eight Rust answers against K with the screen absent and present.
The ARM64 run executes the cross-compiled Rust probe and the actual
compiler-emitted C together on QEMU virt, Cortex-A57, using the
aarch64-linux-android core. It does not measure a physical Mac.

| Inputs | x86-64 min | x86-64 max | ARM64 min | ARM64 max |
|---|---|---|---|---|
| +0, +0 | +0 | +0 | +0 | +0 |
| +0, −0 | −0 | −0 | −0 | +0 |
| −0, +0 | +0 | +0 | −0 | +0 |
| −0, −0 | −0 | −0 | −0 | −0 |

Every entry matched bit for bit. [README](README.md) lists the optional
cross-check tools. A normal run always checks the native target.

## Reviewer mutations

The tests use the stock vectors in the check, including the lead's
length and basis fixtures. The rerun does not depend on access to
the reviewer's scratch directory.

| ID | Change | Guard |
|---|---|---|
| m1 | Admit infinite width to division | Equivalent. Every resulting quotient is infinite or NaN and fails the next guard. |
| m2 | Return an infinite preferred ratio | ratio/audit_m2 |
| m3 | Drop form feed from whitespace | words/audit_m3 |
| m4 | Skip the last trailing space | ratio/audit_m4 |
| m5 | Lower the maximum pixel value by one float | length/audit_m5 |
| m6 | Reverse the vmin ordering | basis/audit_m6 |
| m7 | Accept an empty attempt before a comma | attempts/audit_m7 |
| m8 | Use ASCII whitespace for Unicode trim | words/audit_m8 |
| m9 | Subtract the suffix length without checking it fits | length/audit_m9 |
| m10 | Return the first zero on a second-operand tie | basis-m10 |

The foundations check first passes the unchanged fixtures and then
requires a failed test on each edited program. A compile error,
timeout or missing test entry does not count as a refusal.

## G3. Runtime binding and generated comparisons

The unmodified suites on stock and integrated builds each passed
153 style and 30 dependent SVG tests. The adapter replay matched
1,588 generator records and the entire 211,712-byte schema. Skipping
each observed K binding separately gave 368 detected failures, with
no uncalled required entry and no surviving skip. The two sets of
successful-answer probes cover five retained operations and three
resolved-write calls. All eight changed the output. The regression
checks also require failures for six style and five dependent skips.
The former counts of 321 skipped bindings and five replacements were
from the earlier join. The current report records the executed set.

The generator output changed when skipping each of `ks_build_schema`,
`ks_schema_default`, `ks_codec_emit` and `ks_emit_storage`, with process
exit zero. Skipping `ks_write_validate_domain` changed output and
aborted the negative control (exit −6). The normal generator passed.
The three error calls also changed results with exit zero.

The parser generator compared a million cases apiece for pixel,
viewport, ratio, fallback and safe area. The schema generator compared
163,221 admissions and 836,779 refusals. The retained-row comparison
ran a million rounds, including inline typed equality. The independent
shared relative and resolution probe ran another million, including
701,326 changed writes and 249,526 text pixel values.

## Remaining partial files

* build.rs still loses the precise schema diagnostic and needs a
  segmented image above 429,496,728 source bytes.
* src/generated.rs still uses direct mutable Rust storage, Arc
  lifetimes, composite typed equality, typed patch application,
  retained children, callbacks and schema provider types.
* src/lib.rs still exposes typed Rust reexports, formatting arguments
  and stderr operations.

See [the evidence](evidence.json) for the commands, skipped binding
outcomes, per-target checks and generated comparison counts.
