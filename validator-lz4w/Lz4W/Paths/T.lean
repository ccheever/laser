import Lz4W.Paths.TPath

/-! [observed] Slice T: the exact frozen MatchTailCopy statement and its local
helper inventory. The audit is transitive through every helper used by the path.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact match-tail slice.
-/
namespace Lz4W.Paths.T

-- [observed] This assignment checks the public type without additional premises.
example : Lz4W.Split.MatchTailCopy := matchTailCopy

#print axioms Lz4W.Machine.prefix_of_bytes
#print axioms Lz4W.Machine.bytes_of_prefix
#print axioms prefix_append_match
#print axioms periodic_read
#print axioms prefix_write
#print axioms ops_word
#print axioms chain_segment
#print axioms transfer_mem
#print axioms transfer_prefix
#print axioms transfer_regs
#print axioms transfer_segment
#print axioms chunk_control
#print axioms chunk_loop
#print axioms byte_loop
#print axioms byte_test
#print axioms chunk_test
#print axioms chunks
#print axioms start136
#print axioms start152
#print axioms capacity_refusal
#print axioms exact_copy
#print axioms departure
#print axioms match_step
#print axioms resume_after_match
#print axioms resume_match_over
#print axioms resume_token_at_end
#print axioms resume_refused
#print axioms step_refuse_at_end
#print axioms capacity_invariant
#print axioms completed_invariant
#print axioms match_end_invariant
#print axioms tail_cut
#print axioms matchTailCopy

end Lz4W.Paths.T
