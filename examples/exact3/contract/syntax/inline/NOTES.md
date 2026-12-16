## For the lead

The frozen tree schema has no shape for type IDs 115 through 119. Please
add CsExpanded, CsOwnedRow, CsThunk, CsOwner and CsInstance as declared
in shared.lsrk to tree/schema.lsrk, including tuple shapes for
(String, Vec<Instance>), (String, (Expr, Owner)), (Expr, Owner),
(String, (Owner, u32)) and (Owner, u32). Until then the expansion can
use private work objects with the same field ordering.

The normalizer's cs_norm_splits already implements normalize_stack_splits.
Keep that one implementation in the production join.

## Dependency requests

There is no substitute/sources.txt at 03cc742837. The group needs
cs_expand_file, cs_subst_values, cs_resolved_derives and cs_share_calls
from PLAN.md. It also needs expression and statement substitution,
outcome subjects, resource request arguments and page continuations,
renamed_locals, share_props, resolve and hygiene with the same lexical
scope and call-target shadowing as the pinned crate. In particular,
a callee can read a name hidden by a parameter of the caller.
The expansion needs a substitute environment it can suspend on a
use, snapshot for a fill and restore on return. The local request
formats are recorded beside their builders in view.lsrk, prepare.lsrk,
route_use.lsrk, requests.lsrk, sharing.lsrk and finish.lsrk.

The scope group already has cs_implicit_notfound and
cs_implicit_notfound_view. Its latter operation requests an ordinary
parser reply per generated screen. The current group adapter keeps
that parser and the Rust context while the public file pipeline and
expanded result codec are incomplete.

## Integration boundary

The production manifest needs the normalizer's private object operations,
cs_norm_copy_node and cs_norm_splits, and cs_match_pattern_bindings from
tree. The internal ABI uses normalizer offsets. Exclude oracle/identity.lsrk
from any production join. Test-only probes include identity substitutions
for selected arguments without local references.
