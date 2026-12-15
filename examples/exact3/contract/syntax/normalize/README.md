# Normalizing a merged syntax tree

The input is a scoped File in the shared postorder document layout in
[PLAN.md](../PLAN.md). The caller owns the source generation and the
backing loans. The normalizer owns its temporary generation, work stacks,
name resolution, synthesis, diagnostics and the lengths of its output.
It takes no references across calls. A fresh call can retry with larger
loans after capacity refusal. Discard the whole attempt on a trap.

| Rust interface | K counterpart | Owner |
| --- | --- | --- |
| normalize_vnext::normalize_merged(&mut File) | cs_normalize_merged | K writes a replacement File or reports the first SyntaxError and the edits completed before it. The parser drops the file on error. |
| EXACT_RM_RESOURCE | CS_EXACT_RM_RESOURCE | K static UTF-8 bytes |
| EXACT_RM_SHAPE | CS_EXACT_RM_SHAPE | K static UTF-8 bytes |
| merge_attrs (parent-visible) | cs_norm_merge | K owns the ordered result, retaining duplicate overrides |
| outcome::rewrite_component_outcomes (parent-visible) | cs_norm_outcomes | K owns scoped bindings, gate use and hoists |
| view::normalize_view_nodes (parent-visible) | cs_norm_view | K owns node lists, expansion and validation |
| view::WITH_STYLE_ALLOWED (private module) | CS_NORM_WITH_STYLE_ALLOWED | K static table |

The parser calls the same normalization entry after declaration recovery
succeeds. The scope pass supplies a merged input. Neither is required to
construct a file for this pass. The oracle and adapter are test scaffolding.
Run ./check.sh with the port environment and RUST_TREE pointing at Exact3.
Use ./check.sh build without Rust and ./check.sh bench for paired samples.
