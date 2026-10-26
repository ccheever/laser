import S4Homes.Recipe.Data.Build
import S4Homes.Recipe.Transport
import S4Homes.R3.Data.Trace

/-!
[observed] Unchanged proved data primitives, reused by the recipe port.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved row without new memory semantics.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
export R3.Data (CodeRef PoolRef LocalBranches PoolReferences Scoped scoped_append poolReferences_append Produces produces_pure produces_lift produces_fresh produces_emit produces_instruction produces_mark produces_bind produces_if produces_close_mark produces_forIn produces_scoped_empty)
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
