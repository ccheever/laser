# Incremental grid lanes

This module implements the private synchronous entry point called by the
grid solver. Its only caller-facing result is a layout fragment, a
decline or a refusal. The slow frame is independent. The table gives
the intended boundary. See [coverage](coverage.csv) for tested status.

| Rust entry or state | K counterpart | Owner |
|---|---|---|
| try_answer_cold_grid_lanes and inner | gd_try_answer_cold_grid_lanes, gd_update_route | K chooses the trial and rollback. ColdContext stores the observation marks. |
| LanesParams, record_matches | gd_update_parent, gd_update_record | K validates the current node and prior descriptor. API holds typed spaces, tracks and style. |
| is_explicit_placement | gd_update_explicit | K classifies both line tags. |
| try_append_grid_lanes | gd_update_begin, gd_update_step | K checks prefix, count and credit, then resumes the previous cursor. |
| try_patch_grid_lanes | gd_update_begin, gd_update_step | K restores the checkpoint, repacks and stops when every lane agrees. |
| splice_overlays | gd_update_overlay | K selects indices and validates geometry before ChildList replacement. |
| solve_cold_grid_lanes | gd_update_step | K starts from empty depths and generates sparse checkpoints. |
| solve_lanes_child, SolvedChild | gd_update_child, gd_update_offset | K selects the solver and computes geometry, containment and transfer requests. |
| record_child_obs | gd_update_commit | API appends an observation only on request. |
| finish_lanes_fragment | gd_update_finish | K computes size, overflow, proof and publication flags. API stores the fragment and optional bookmark. |

The draft is local to one synchronous trial. Its mutable words belong to
the K solver. A caller lends storage for the duration of the call chain.
The host owns the actual persistent API lists and arena, and applies
edits to a private copy. A retained child must be transferred to a list
or released once. An abandoned trial drops its list and truncates both
observation streams before a retry. Publication transfers the completed
list to a new fragment. Previous records stay immutable.

## Commands and ownership checks

Run `./check.sh` from this directory for the Lean release library, Rust
harvest, three execution arms, Wasm replay and fixed faults. Use
`./check.sh replay` for the committed vectors and private traces.
`./check.sh bench` builds two optimized copies of the pinned crate with
one shared layout API. One copy replaces only lanes/incremental.rs.
The crate root's `./check.sh joined-bench` repeats the transaction
workload with every landed replacement.

The [continuation](trial.lsrk) has a fixed 1,920-byte loan. A call to
[gd_update_step](step.lsrk) checks that the reply matches the outstanding
request. The two typed lists and the checkpoint directory stay in the
layout API. K chooses every index, save, replace and transfer. The
adapter maps the return codes as follows.

| Reply | Action |
|---|---|
| 0, 1, 15 | Drop the draft, mark a transient decline for 1 or release the just-solved child for 15. K selects retry or decline. |
| 2, 3, 4 | Allocate or clone a private draft, supply one epoch observation, or apply K's overlay checks. |
| 5, 6, 7 | Load the tail, restore the selected checkpoint or replay a clean item. |
| 8, 9, 16 | Compare a checkpoint, write its replacement, or restore the tail after convergence. |
| 10, 11, 12 | Supply placement facts, solve a requested child or apply an edit mask. |
| 13, 14 | Read the final baseline or charge and publish the completed result. |

For an append the child list consumes the existing retained hold. For
a replacement the API takes its own hold before the temporary one is
released. The adapter's Held guard also handles an invalid relative
offset and a non-contained replacement. The old record has no ownership
of child fragments. A prefix copy must start after the fragment read
loan ends, because copying a partial chunk retains fragments.

The [harvest](oracle/suite.py) inserts observational calls in a scratch
copy of the private Rust functions. It runs the eight original cases
and 128 additional finish calculations. The [traces](oracle/scenarios.py)
supply the internal continuation events separately, including malformed
replies, a missing previous serial, an oversized batch, a short budget,
an occupied lane 63, exact convergence, retry and a refused replacement.
The Rust test files in the joined overlay remain byte-identical.
