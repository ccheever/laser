import S4Homes.Recipe.Data.CellWrite
import S4Homes.Recipe.Transport
import S4Homes.R3.Data.HomeWrite

/-!
[observed] Unchanged proved data primitives, reused by the recipe port.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved row without new memory semantics.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
export R3.Data (writeHome_linear writeHome_memory writeHome_bits writeHome_read writeHome_outside writeHome_initializes writeHome_other)
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
