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
