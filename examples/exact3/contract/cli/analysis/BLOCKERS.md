# Contract CLI analysis blockers

## Remaining source files

The first missing provider for each row is named in the lead's PLAN.
Each number is the physical size of the row whose completion it blocks.
The count includes code already covered at rung 2. These are integration
dependencies. No compiler change is requested.

| Rust source | Lines held at partial | Required capability | Minimal call |
|---|---:|---|---|
| src/lowered.rs | 897 | Graph must return a loaded source graph and its live file leases from `cli_load_in`. | [lowered](repro/lowered.lsrk) |
| src/termination.rs | 301 | Snapshot must visit manifest entries with admitted plans and verification maps via `cli_compile_entries`. | [termination](repro/termination.lsrk) |
| src/build_advice.rs | 236 | Graph must supply a common partial or admitted graph for independent findings via `cli_graph_base_in`. | [build_advice](repro/build_advice.lsrk) |
| src/collection.rs | 126 | Imports must read the entry at the chosen boundary via `cli_read_entry_source`, including the overlay and directory handle. | [collection](repro/collection.lsrk) |

* In lowered, `compile_path_lowered` consumes the file and sources.
  The Rust checker still owns the HoleInfo payloads. Rust retains
  path-indexed source text, expansion, checked ASTs, assertion and route
  evaluation, account finalization, admission, maps and encoded plans.
  The K arena owns the ordered index and replacement rule.
* In termination, `check_app` uses `Manifest::read` and
  `snapshot::inspect_entries`. The original callback supplies Check,
  coverage, typed report and warning payloads and inspector error text.
  K orders reports and refusals and writes placement messages.
* In build_advice, `compile_in` must share one loaded file across
  independent surface, clock, terminal and compilation passes. Rust still
  produces their typed findings, resolves locations and joins diagnostics.
  K computes ranks and warning order.
* In collection, `compile_in` requires the admitted publication from
  lowered. The bridge holds the real envelope, plan, source map, canonical
  directory and errors behind K's result handles. Rust also supplies
  `app_root`. Path canonicalization and filesystem reads remain host calls.

## Reproduction

Run `python3 -B repro/check.py` in the analysis group. The script first
scans published CLI K functions, excluding reproducers. All four names
were absent. The isolated calls use an illustrative request handle.
They deliberately have no imports for the missing functions. The
diagnostics demonstrate the unresolved references. A published
implementation will require an import and its actual signature.
The captured output on Laser 3214567e follows.

```text
build_advice.lsrk cli_graph_base_in []
check build_advice.lsrk: FAILED (0.33 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (116..149): unknown K function `cli_graph_base_in`
    hint: Declare the function or import it from its defining module.
collection.lsrk cli_read_entry_source []
check collection.lsrk: FAILED (0.40 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (132..169): unknown K function `cli_read_entry_source`
    hint: Declare the function or import it from its defining module.
lowered.lsrk cli_load_in []
check lowered.lsrk: FAILED (0.26 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (96..123): unknown K function `cli_load_in`
    hint: Declare the function or import it from its defining module.
termination.lsrk cli_compile_entries []
check termination.lsrk: FAILED (0.22 ms, 1 diags, 0/0 checks deleted)
  [LSR0102] Error line 3:2 (126..161): unknown K function `cli_compile_entries`
    hint: Declare the function or import it from its defining module.
```

## Limits and test failures

The bridge splits warning batches only between records. One warning
whose ID and message exceed u32 together, a single oversized formatted
refusal, counts beyond u32 and oversized encoded plans still need
chunked loans. Some conversions can trap on these inputs. The warning
rank buffer is scratch and may have a written prefix after a malformed
later range. Only a successful return permits publication. Neither the
fixed cases nor the generated inputs establish equivalence at all
limits. Reverse-order hole insertion can require quadratic moves.

All five Rust test files stay replayed. Two original ported.rs tests
fail with `apps/frame/app.contract: the plan bytes differ`.
The offline stock suite exits 101 and the it binary reports
`fatal runtime error: stack overflow, aborting`. Replaying its unreported
suffix isolates `stack_depth::deep_whens_fit_a_small_stack`. Preserve
the test's 2 MiB stack. See REPORT.md and the named sets in evidence.json.

## Friction

* The original reducer traverses a borrowed Check and Plan. The bridge
  packs flags and parallel numeric slices. A producer lending typed
  rows would remove that packing. Record imports work today.
* A one-row diagnostic test once failed with `LSR0202 unused import
  cli_diagnostic_write from module diagnostics`. The permutation only
  needed IDs. Removing the unused import fixed the error.
* A fixed array could test the extent predicate but missed a disabled
  caller guard. A sparse u32-length test loan in K would make this easy
  to test in Pilot. The native C test uses a read-only anonymous mapping
  at the boundary and exercises the public gather.
* The odd-length rank test originally failed for two reasons. Two
  changed guards survived. Giving it a valid prefix and no excess bytes
  isolated the guard. A changed hole search condition timed out on a
  miss. Trying the empty loan first exposes the out-of-range read and
  now refuses it. The final samples record all six equivalent changes.
* Cargo ignores an external rlib changed behind the compiler wrapper.
  The scratch installer includes its digest in each overlay module
  to invalidate the build. Tracking the artifact as a build dependency
  would remove that step.
