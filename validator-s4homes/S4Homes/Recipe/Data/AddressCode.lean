import S4Homes.Recipe.Data.Scratch
import S4Homes.Recipe.Data.Support
import S4Homes.Recipe.Transport
import S4Homes.R3.Data.AddressCode

/-!
[observed] Unchanged proved data primitives, reused by the recipe port.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved row without new memory semantics.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
export R3.Data (poolAddressCode addressPrefix_value addressSuffix_value poolAddress_value descriptorAddress_code addressPrefix_safe addressSuffix_safe resolve_poolAddress fieldAddress_runs_base bufferPart_nonprivate descriptor_runs)
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
