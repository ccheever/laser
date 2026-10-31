import SDscan.Split.InlineIdent.Code
namespace SDscan.Split.InlineIdent
open Validator
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem scalar_advance_offset : (8#64)+18446744073709551276#64 = -(332#64) := by decide +kernel

#print axioms scalar_advance_offset
end SDscan.Split.InlineIdent
