# Frozen compiler user trial

Read only the requested briefs, README.md, brief.md, carried.tide and
extra.tide. No implementation/tests, git, network, agents, native execution,
or changes to original files. All builds used:
`python3 -B tide.py build INPUT.src -o probe.o`.

- extra.src compiled (exit 0). It checks unequal counts before edits,
  visits inputs in order, checks the destination before each update, and
  loads the current bin so repeated indices see prior writes. Documented
  u64 arithmetic wraps. Example: index=[1,1], value=[3,4], bins=[9,10]
  should return 2 with bins=[9,17]. With index=[1,2], it should return 1
  with bins=[9,13]. Empty equal inputs return 0; unequal counts return
  UINT64_MAX unchanged. These examples were not executed. No helper needed.
- split.src includes the original carried.tide unfold verbatim, including
  its lock annotation, and only the required additional split entry.
  Build exit 1: `tide: split.src:19: split: unknown operation unfold`.
  Preserved as refused-split.src. README explicitly excludes cross-entry
  calls; the required real reuse and editable slices remain blocked.
  No copied algorithm or seed-zero shortcut was substituted.
- partition.src attempts a reusable two-edit swap helper, no scratch,
  preserving remainders and returning swaps+3. Build exit 1:
  `tide: partition.src:1: helper needs unannotated arguments and a single return expression`.
  Preserved as refused-partition.src. The unannotated helper needs stores
  and statements, forbidden by the documented expression-helper model.
  No manual inlining or extra public function was substituted.
- overlap.src changes only the partition split logic, extending the left
  slice by one only for 0 < k < count. Its final build exits 1:
  `tide: overlap.src:1: helper needs unannotated arguments and a single return expression`.
  An initial endpoint form met the same diagnostic. This helper refusal
  does not establish static overlap detection or runtime rejection.

Exact u32 k is documented and used; no u64 fallback or host widening
obligation was introduced. Slicing, ownership recovery, zero-count transfers,
non-inlined calls and runtime behavior remain unverified. No native binary
was run. No extra scheduling/register demand was attempted; unchanged
unfold retains its lock request, but split fails before composed control
can be established. No linked-code check was possible without an executable.
