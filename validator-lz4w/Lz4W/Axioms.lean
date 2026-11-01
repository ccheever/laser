import Lz4W.Split.Assembly
import Lz4W.Sanity
import Lz4W.Machine
import Lz4W.Concrete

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

/-! [observed] Slice M: every shared helper is audited under the same standard-axiom boundary. -/

#print axioms Lz4W.Machine.abi_refl
#print axioms Lz4W.Machine.abi_trans
#print axioms Lz4W.Machine.abi_pc
#print axioms Lz4W.Machine.abi_flags
#print axioms Lz4W.Machine.abi_mem
#print axioms Lz4W.Machine.abi_writeX
#print axioms Lz4W.Machine.abi_write
#print axioms Lz4W.Machine.abi_writeV
#print axioms Lz4W.Machine.abi_writeback
#print axioms Lz4W.Machine.exec_abi
#print axioms Lz4W.Machine.image_formABI
#print axioms Lz4W.Machine.image_abi
#print axioms Lz4W.Machine.image_abi_noForbidden

#print axioms Lz4W.Machine.accesses_memory
#print axioms Lz4W.Machine.accesses_pair
#print axioms Lz4W.Machine.stores_memory
#print axioms Lz4W.Machine.stores_pair
#print axioms Lz4W.Machine.access_memory_iff
#print axioms Lz4W.Machine.access_pair_iff
#print axioms Lz4W.Machine.access_none
#print axioms Lz4W.Machine.access_load_source
#print axioms Lz4W.Machine.access_memory_dst
#print axioms Lz4W.Machine.access_pair_source
#print axioms Lz4W.Machine.access_pair_dst
#print axioms Lz4W.Machine.storesIn_of_accessSafe
#print axioms Lz4W.Machine.runStoresIn_of_safeRun

#print axioms Lz4W.Machine.instruction_bound
#print axioms Lz4W.Machine.image_decode
#print axioms Lz4W.Machine.fetch_at
#print axioms Lz4W.Machine.decode_at
#print axioms Lz4W.Machine.step_at
#print axioms Lz4W.Machine.image_static_at
#print axioms Lz4W.Machine.safe_at
#print axioms Lz4W.Machine.fetch_of_frame
#print axioms Lz4W.Machine.fetch_of_run

#print axioms Lz4W.Machine.ptr_zero
#print axioms Lz4W.Machine.ptr_ptr
#print axioms Lz4W.Machine.ptr_toNat
#print axioms Lz4W.Machine.ptr_injective
#print axioms Lz4W.Machine.contains_ptr
#print axioms Lz4W.Machine.contains_range
#print axioms Lz4W.Machine.bytes_congr
#print axioms Lz4W.Machine.frame_refl
#print axioms Lz4W.Machine.frame_trans
#print axioms Lz4W.Machine.source_of_frame
#print axioms Lz4W.Machine.placed_of_frame
#print axioms Lz4W.Machine.exec_frame
#print axioms Lz4W.Machine.exec_preserves
#print axioms Lz4W.Machine.run_frame

#print axioms Lz4W.Machine.address_offset
#print axioms Lz4W.Machine.address_register
#print axioms Lz4W.Machine.address_pre
#print axioms Lz4W.Machine.address_post
#print axioms Lz4W.Machine.writeX_mem
#print axioms Lz4W.Machine.writeback_mem
#print axioms Lz4W.Machine.readX_writeX_same
#print axioms Lz4W.Machine.readX_writeX_other
#print axioms Lz4W.Machine.readX_writeback
#print axioms Lz4W.Machine.readV_writeback
#print axioms Lz4W.Machine.writeLE_byte
#print axioms Lz4W.Machine.writeLE_capacity
#print axioms Lz4W.Machine.exec_memory_eq
#print axioms Lz4W.Machine.exec_pair_eq
#print axioms Lz4W.Machine.load_scalar
#print axioms Lz4W.Machine.load_scalar_byte
#print axioms Lz4W.Machine.load_q
#print axioms Lz4W.Machine.load_q_byte
#print axioms Lz4W.Machine.load_memory
#print axioms Lz4W.Machine.store_memory
#print axioms Lz4W.Machine.store_byte
#print axioms Lz4W.Machine.store_scalar_byte
#print axioms Lz4W.Machine.store_q_byte
#print axioms Lz4W.Machine.store_frame
#print axioms Lz4W.Machine.pair_store_memory
#print axioms Lz4W.Machine.pair_store_frame
#print axioms Lz4W.Machine.pair_load_memory
#print axioms Lz4W.Machine.pair_load_first
#print axioms Lz4W.Machine.pair_load_second
#print axioms Lz4W.Machine.pair_load_first_byte
#print axioms Lz4W.Machine.pair_load_second_byte
#print axioms Lz4W.Machine.pair_store_first_byte
#print axioms Lz4W.Machine.pair_store_second_byte
#print axioms Lz4W.Machine.memory_post_base

#print axioms Lz4W.Machine.fail_word
#print axioms Lz4W.Machine.fail_ret_word
#print axioms Lz4W.Machine.fail_exec
#print axioms Lz4W.Machine.refusal_exit_at
#print axioms Lz4W.Machine.route_refused_iff
#print axioms Lz4W.Machine.refusal_exit

#print axioms Lz4W.Machine.safe_zero
#print axioms Lz4W.Machine.safe_single
#print axioms Lz4W.Machine.safe_cons
#print axioms Lz4W.Machine.safe_snoc
#print axioms Lz4W.Machine.segment_step_at
#print axioms Lz4W.Machine.run_frame_of_safe
#print axioms Lz4W.Machine.run_abi_of_safe

/-! [observed] Review revision: entry limits, dynamic footprint and concrete evidence. -/
#print axioms Lz4W.entry_refusal_budget
#print axioms Lz4W.entry_sizes_faithful
#print axioms Lz4W.Machine.accesses_stores
#print axioms Lz4W.Machine.access_readLE
#print axioms Lz4W.Machine.image_footprint_form
#print axioms Lz4W.Machine.exec_access_congr
#print axioms Lz4W.Concrete.entry_inhabited
#print axioms Lz4W.Concrete.cases_entry
#print axioms Lz4W.Concrete.empty_machine
#print axioms Lz4W.Concrete.empty_checked
#print axioms Lz4W.Concrete.oversize_machine
#print axioms Lz4W.Concrete.old_end_machine
#print axioms Lz4W.Concrete.old_end_abstract
#print axioms Lz4W.Concrete.literalCopy_end_pos

/-! [observed] Shared helper hoist: arithmetic, continuation, prefixes and checked word paths. -/
#print axioms Lz4W.Machine.cmpFlags_eq
#print axioms Lz4W.Machine.sub_result
#print axioms Lz4W.Machine.sub_zero
#print axioms Lz4W.Machine.sub_carry64
#print axioms Lz4W.Machine.sub_carry32
#print axioms Lz4W.Machine.condition_eq_sub
#print axioms Lz4W.Machine.condition_hs
#print axioms Lz4W.Machine.condition_lo
#print axioms Lz4W.Machine.condition_ls
#print axioms Lz4W.Machine.condition_hi
#print axioms Lz4W.Machine.condition_lo32
#print axioms Lz4W.Machine.condition_hs32
#print axioms Lz4W.Machine.cmp_z
#print axioms Lz4W.Machine.cmp_eq
#print axioms Lz4W.Machine.cmp_hs
#print axioms Lz4W.Machine.cmp_lo
#print axioms Lz4W.Machine.cmp_ls
#print axioms Lz4W.Machine.cmp_hi
#print axioms Lz4W.Machine.cmp_lo32
#print axioms Lz4W.Machine.cmp_hs32
#print axioms Lz4W.Machine.ptr_sub_ptr
#print axioms Lz4W.Machine.ptr_sub
#print axioms Lz4W.Machine.ptr_sub_base
#print axioms Lz4W.Machine.ofNat_sub
#print axioms Lz4W.Machine.phaseRank_bound
#print axioms Lz4W.Machine.phaseRank_step
#print axioms Lz4W.Machine.walk_stable
#print axioms Lz4W.Machine.resume_phase_step
#print axioms Lz4W.Machine.bytes_get
#print axioms Lz4W.Machine.prefix_of_bytes
#print axioms Lz4W.Machine.bytes_of_prefix
#print axioms Lz4W.Machine.write_prefix
#print axioms Lz4W.Machine.transfer_prefix
#print axioms Lz4W.Machine.prefix_mono
#print axioms Lz4W.Machine.Trace.segment
#print axioms Lz4W.Machine.words_trace
#print axioms Lz4W.Machine.words_segment
#print axioms Lz4W.Machine.execWords_append
#print axioms Lz4W.Machine.wordsSafe_append
#print axioms Lz4W.Machine.condition_zero
#print axioms Lz4W.Machine.condition_one
#print axioms Lz4W.Machine.condition_two
#print axioms Lz4W.Machine.condition_three
#print axioms Lz4W.Machine.condition_eight
#print axioms Lz4W.Machine.condition_nine
