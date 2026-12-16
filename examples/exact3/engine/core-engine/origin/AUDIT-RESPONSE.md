# Origin audit response

The four rows remain at rung 2. The three source files are partial and
the test file is replayed. The independent report was against aa4e82d684.
The response also checks the shared shell and journal work that landed
on the lane after that revision.

## F1. Mounted order and geometry

I reproduced the stale-root result on the old ABI. It returned 4294967296
instead of zero. The stale-children, repeated-visit and extra stale-root
tests also failed on native, sanitized native and Pilot before the change.

The stack now admits the root count plus the number of edges, computed
in u64. When a branch finishes, its path link is cleared. A second visit
emits the same row again. A link to an active ancestor still refuses.
The bridge retries a short output through the u32 maximum, independently
of scratch or malformed-input errors. The test inputs exercise the
function boundary. The audit did not establish that a normal engine
can produce stale roots.

* oracle/numbers.rs and oracle/empty_reader.js send slot 9, generation
  zero, over zero mounted rows and expect an empty prefix. The native
  comparison also walks a 100,000-deep chain.
* test_ce_origin_stale_children visits root 1 with children 2, 7, 8, 9,
  4 and gets 20, 30. test_ce_origin_stale_root has two stale roots and
  one row. test_ce_origin_revisit visits two roots with two references
  to the same image and expects six results from two live rows.
  test_ce_origin_preorder still checks cycles, malformed child ranges,
  stale generations and short output.
* The optional standalone generator in repro/traversal.rs checks 20,000
  acyclic graphs for both scroll and image traversal. Run it after
  check.sh as described in research.md.

Geometry now writes the hash index into the loaned CeOriginBox rows.
There is no arena allocation to refuse. Tests include reused heads,
bucket collisions, a repeated key, self-parenting, horizontal and
observed scrolling. The published_action engine probe reads a 120-unit
width from a real published frame and drains its scheme command exactly
once.

## F2. Empty routeless URL

The stock GRID plan refuses the empty URL with the exact public message
`open / for a plan without routes (got )` and remains closed. The new
capture row is `launch 1 0`. The adjacent cases cover "/gone" and "/".
M10 now fails test_ce_origin_replay_0. The bridge repeats the public
message assertion in oracle/harvest.rs.

## F3. Fallback dispatch

test_ce_origin_keys now passes a real handler with fallback set for
both modal and root targets, and also checks an absent target and
an absent handler. Moving fallback ahead of the handler test (M08)
fails that K test.

## F4. Runtime calls

oracle/adapter/proof.py checks 57 public methods, 13 shared calls and
23 secondary calls in named fixtures. The 16 requested symbols are
covered by the harvest and published_action fixtures. For the direct
K call from ce_origin_launch into ce_origin_open_carry, a separate
instrumented archive marks the refusal in the callee. The binding
observes the marked result and strips the mark. A hit on the outer
launch alone cannot satisfy that check. The ordinary archive supplies
the differential and original suite results.

The proof build also seeds the reviewer's Rust substitutes for
ce_origin_advance and ce_origin_opacity and drops ce_sync_geometry_frames.
Each substitution must fail the corresponding fixture. The existing
public stock-body substitutions and independent wrong-return controls
remain in the check.

## Other observations

* The four changed implementations or vector sets have fresh 40-fault
  sweeps with two jobs and a focused Wasm stage before full replay.
  Of 160 faults, 158 failed and two were equivalent. The mounted
  comparison only chooses a side after an equal-slot generation miss.
  The work_events operation ignores the changed argument. The exact
  changes and the older staging equivalence are in mutation-survivors.tsv.
* The JSON beside each TSV records its SHA-256 and input provenance.
  The four recent sweeps bind the source, compiler pin and executable,
  fixed cases, scripts, dependencies, vendor files and assembled programs.
  Their verifier changed after collection to distinguish platform-specific
  executables sharing a pin. The manifest preserves both script hashes.
  The check compares all inputs and reports binary equality separately.
* Per the coordinator, the four unchanged files retain historical
  results. For access, catalog and staging the group inputs come from
  preserved copies. The shared inputs and pins come from the corresponding
  result commit. For origin_hooks the commit is the only reconstruction.
  These hashes are retrospective. The runner checks these tables,
  changed lines, implementation hashes and pins separately and gives them
  no credit as fresh sweeps of the current join. The ordinary run tests
  40 named changes on current K with a passing baseline for each file.
* The newest base snapshot remains 007. The vendored file matched by
  content. The build uses the environment and no Rust-generated K.
  The no-Rust clone reproduced the native archive and Wasm module.
* The companion adapter lends UTF-8 windows for the catalogue and
  overlapping windows for role tokens. Action names, URLs and public
  error details also pass in parts. The generated Rust comparisons
  exercise small windows, Unicode boundaries, empty and missing fields,
  duplicates, invalid UTF-8 and short output. This tests the splitting
  logic without allocating a 4 GiB string.
* The original stock contract still fails E0063 at the core-link
  fixture, missing Links.clipboard. The runner requires an identical
  original diagnostic with the adapter. It also regenerates just that
  external fixture with the repository generator, compares the stock and
  adapted contract rosters and results, and restores the original file.
  REPORT.md and evidence.json separate these runs from rung 3 credit.
  The other outstanding work is itemized in coverage.csv and NOTES.md.
