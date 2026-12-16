## For the lead

The frozen tree schema has no shape for type IDs 115 through 119. Please
add CsExpanded, CsOwnedRow, CsThunk, CsOwner and CsInstance as declared
in shared.lsrk to tree/schema.lsrk, including tuple shapes for
(String, Vec<Instance>), (String, (Expr, Owner)), (Expr, Owner),
(String, (Owner, u32)) and (Owner, u32). Until then the expansion can
use private work objects with the same field ordering.

The normalizer's cs_norm_splits already implements normalize_stack_splits.
Keep that one implementation in the production join.
