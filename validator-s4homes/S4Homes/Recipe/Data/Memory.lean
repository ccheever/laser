import S4Homes.Recipe.Transport
import S4Homes.R3.Data.Memory

/-!
[observed] Unchanged proved data primitives, reused by the recipe port.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved row without new memory semantics.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
export R3.Data (public_access_bytes source_access_machine ty_read_congr fieldLoad_source_value writeLE_congr_at value_write_congr_at)
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
