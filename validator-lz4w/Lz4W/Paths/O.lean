import Lz4W.Paths.OSlice

/-! [observed] Slice O: the frozen OffsetCheck interface, with all local helper
axioms exposed for the final assembly audit.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — unconditional offset word slice.
-/
namespace Lz4W.Paths.O

#check (offsetCheck : Lz4W.Split.OffsetCheck)

#print axioms Lz4W.Machine.sub_result
#print axioms Machine.cmp_eq
#print axioms Machine.cmp_z
#print axioms Machine.cmp_lo
#print axioms Machine.cmp_ls
#print axioms Machine.cmp_hi
#print axioms exec_sub
#print axioms exec_cmp
#print axioms exec_cmpi
#print axioms exec_cmp32i
#print axioms segment_of_checked
#print axioms Lz4W.Machine.ptr_sub_ptr
#print axioms Lz4W.Machine.ptr_sub
#print axioms input_listed
#print axioms offset_listed
#print axioms depart_listed
#print axioms short_listed
#print axioms capacity_listed
#print axioms input_execute
#print axioms input_segment
#print axioms exec_ccmp
#print axioms offset_execute
#print axioms offset_segment
#print axioms exec_mov5
#print axioms exec_nibble
#print axioms low_nibble
#print axioms low_nibble32
#print axioms depart_execute
#print axioms depart_segment
#print axioms exec_add4
#print axioms short_execute
#print axioms short_segment
#print axioms capacity_execute
#print axioms capacity_segment
#print axioms bytes_get_nat
#print axioms offset_load_nat
#print axioms resume_offset_step
#print axioms resume_length_step
#print axioms resume_offset_missing
#print axioms resume_offset_invalid
#print axioms resume_offset_length_over
#print axioms exit_after_refusal
#print axioms route_offset_iff
#print axioms offset_at
#print axioms offsetCheck

end Lz4W.Paths.O
