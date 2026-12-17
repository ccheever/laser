# Additional scale test after design

Use the same borrowed, initialized, disjoint-edit rules as the brief.
Write Tide for these actual Ibex3 routines using the frozen compiler.
Try the original ABI and no additional scratch. Do not simplify behavior
to make it compile. Report any unsupported program with the exact refusal.
The evaluator supplies native tests and independent expected answers.

1. 'pass_limit(graph: read32, edges: read32, limit: u64)' computes a
   conservative upper bound on passes. Return limit itself for limit
   at most 2, UINT64_MAX or malformed geometry. Split graph into
   four-word rows. At word index i each row has two successor word
   offsets and a half-open interval [start, stop) of word indices into
   edges. Those intervals must partition edges in order, endpoints even.
   Each pair of edge words is a target word offset and a register. Count
   rows with at least one of the two successors or any edge target at
   most i. Return min(limit, 2 + count). Here ignore register values
   and do not validate the targets.
2. 'solve(graph: read32, edges: read32, defs: read64, uses: read64,
   incoming: edit64, after: edit64, limit: u64)' computes liveness.
   Before any edit return UINT64_MAX on malformed geometry, limit
   UINT64_MAX, a count in the four u64 columns different from the graph
   word count, a nonzero starting edit word, or invalid targets. Valid
   targets are multiples of four strictly below the graph word count.
   A successor of UINT32_MAX means absent and is valid for either of
   the two ordinary successors only.

   For at most limit passes visit graph rows in descending order.
   Before changing a row, OR the 256-bit incoming rows of the ordinary
   successors, then clear the bits in the defs row. Into that result OR
   each edge target's incoming row after clearing its specified bit
   (register 0..255, little endian, ignore register numbers outside
   the range, preserve all other bits). Write this result to after
   and the same result OR uses to incoming. Read the latest available
   data including earlier edits in this pass. A self edge reads the
   row before the current update. Return the 1-based count at the first
   pass with neither column changed. Return 0 on exhaustion retaining
   all edits, including for limit zero. Empty graph follows the same rule.
