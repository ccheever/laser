# Measured leaves

This group owns layout/api/src/leaf.rs. Join production sources in SOURCES
after the shared declarations, vendored layout unit, core, lengths, tree and
graph. Run `./check.sh` with the environment from PORTING.md and RUST_TREE
pointing to the Exact3 pin. Use `./check.sh bench` for paired samples.

## Interface and ownership

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| LeafSizing (Intrinsic, Block, BlockText, Replaced, Button), is_replaced | LaLeafSizing, LA_LEAF_SIZING_*, la_leaf_sizing_is_replaced | Tree stores the tag and em pair or host ratio flag |
| LeafFailure (Unavailable, InvalidReply, HasChildren) | LA_LEAF_FAILURE_* | Value carried by a refusal |
| LeafMetrics (size, has_natural_size, contributions, ratio, baseline) | LaLeafMetrics | Immutable snapshot copied into a single request |
| MeasureLeaf, natural_block_is_final, measure | LaMeasureLeaf, la_measure_leaf_natural_block_is_final, la_measure_leaf_measure | External sources supply immutable replies on demand. K owns request ordering and validation |
| LeafMetrics::fixed, valid | la_leaf_metrics_fixed, la_leaf_metrics_valid | Core value helpers, reused here |
| LeafMetrics as MeasureLeaf | la_leaf_metrics_measure_leaf_measure | K owns constrained sizes, contributions and ratio transfer |
| LeafSuperseded | LaLeafSuperseded | Ordinary refusal before installation |
| SimpleTree::set_measured_leaf | la_simple_tree_set_measured_leaf | K compares identity before epoch and emits tree updates |
| SimpleTree::replace_measured_leaf_local | la_simple_tree_replace_measured_leaf_local | K selects hint and generation changes and local touch |
| SimpleTree::measured_leaf, has_source | la_simple_tree_measured_leaf, la_simple_tree_has_source | Borrow a posted source by node and generation |
| LeafTable, MeasuredLeaves | la_leaf_table_* | Session supplies backing storage. K owns membership, saved entries and source hold transfers |
| measure_leaf_cached | la_measure_leaf_cached | Session lends one LaLeafMemo keyed by node. K checks epoch, environment and baseline caps |
| apply_block_offer | la_leaf_apply_block_offer | K projects the parent offer before cache lookup |
| frame, LeafFrame::step, answer_inline | LaLeafFrame, la_leaf_frame_step, la_leaf_answer_inline | Jobs hold the source and question. K computes the answer and returns an install request. Graph owns fragment insertion and release |

The test harness and runtime adapter are scaffolding. They do not count
toward the port. The reference stays Rust.
