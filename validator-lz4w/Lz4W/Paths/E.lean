import Lz4W.Paths.EEntry
import Lz4W.Paths.EToken

/-! [observed] Lane E: unconditional proofs of the two frozen slice interfaces.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — entry and token word paths.
-/
namespace Lz4W.Paths.E

#print axioms entrySlice
#print axioms tokenParse
#print axioms Lz4W.Machine.Trace.segment
#print axioms exec_i19
#print axioms exec_i20
#print axioms Machine.ptr_sub_ptr
#print axioms ptr_le
#print axioms ptr_lt
#print axioms scalar_inv
#print axioms refusal_at
#print axioms refusal_after
#print axioms return_after
#print axioms resume_token_step
#print axioms resume_step_non_token
#print axioms entry_oversize
#print axioms entry_empty
#print axioms entry_zero_capacity
#print axioms entry_setup_inv
#print axioms entry_initialized

end Lz4W.Paths.E
