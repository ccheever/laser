import Lz4W.Split.Assembly
import Lz4W.Sanity

/-! [observed] Audit of the image, model and conditional composition. Open
machine statements are ordinary theorem arguments, never declared axioms.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — standard axioms only.
-/
#print axioms Lz4W.Image.size_words
#print axioms Lz4W.Image.size_instructions
#print axioms Lz4W.Image.decodes
#print axioms Lz4W.image_static
#print axioms Lz4W.Abstract.turn_eq
#print axioms Lz4W.Abstract.loop_eq
#print axioms Lz4W.Abstract.resume_head
#print axioms Lz4W.Abstract.run_eq_decode
#print axioms Lz4W.Split.seed_distance_valid
#print axioms Lz4W.Split.run_add
#print axioms Lz4W.Split.safe_append
#print axioms Lz4W.Split.returns_prepend
#print axioms Lz4W.Split.exit_prepend
#print axioms Lz4W.Split.steps_trans
#print axioms Lz4W.Split.segment_refl
#print axioms Lz4W.Split.segment_trans
#print axioms Lz4W.Split.dispatch
#print axioms Lz4W.Split.seek_head
#print axioms Lz4W.Split.head_to_head
#print axioms Lz4W.Split.finish
#print axioms Lz4W.Split.headline_of_slices
#print axioms Lz4W.Split.headline_given_word_slices
#print axioms Lz4W.abstract_overlap
#print axioms Lz4W.abstract_exact_cap
#print axioms Lz4W.abstract_spare_cap
#print axioms Lz4W.abstract_four_final_refuses
#print axioms Lz4W.abstract_zero_offset_refuses
#print axioms Lz4W.abstract_zero_capacity
#print axioms Lz4W.abstract_noncanonical_empty
#print axioms Lz4W.abstract_final_nibble
#print axioms Lz4W.abstract_truncated_extension
#print axioms Lz4W.abstract_input_empty
#print axioms Lz4W.bytes_size
#print axioms Lz4W.resultWord_success_ne_refusal
