import SDscan.Split.Line.LocalSafe
import SDscan.Split.Line.ScalarLoop

/-! [inferred] The entry branch, descriptor load and MOVI reach the vector
loop's first real instruction. Descriptor initialization remains a caller
prefix obligation, stated explicitly rather than inferred from padding.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — include word 76 and both gap header fetches.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def prepared (state : Arm64.State) : Arm64.State :=
  {(state.writeX 1 (descriptor state)).writeV 1 (Showcase.splat 10) with pc := state.pc+17144}

theorem setup_result (state : Arm64.State) : calculate setup state = prepared state := by
  simp +decide [setup,calculate,instruction,gapCode,prepared,descriptor,Lower.movi_value,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,Arm64.State.readX,Arm64.State.writeX,Arm64.State.writeV,BitVec.add_assoc]

theorem setup_frames : ∀ instruction ∈ setup, instructionFrame instruction := by
  intro i member
  simp only [setup,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl
  · exact setup_branch_frame
  · exact gap_frame _ (gap_member 0 (by decide))
  · exact gap_frame _ (gap_member 1 (by decide))

theorem setup_ghost (state : FragmentV1Machine.State) :
    (Word.execute setup state).initialized = state.initialized := by
  change (Word.exec (instruction 1) (Word.exec (instruction 0) (Word.exec (.branch false 17136) state))).initialized = _
  rw [gap_ghost 1 (by decide),gap_ghost 0 (by decide)]
  funext address
  simp only [Word.exec,FragmentV1Machine.written,Arm64.Conformance.stores,List.any_nil,Bool.or_false]

theorem setup_safe (state : FragmentV1Machine.State)
    (home : AccessAllowed state ⟨true,state.machine.readX 6 true+19616,8⟩) : Word.Safe setup state := by
  change Word.Safe [.branch false 17136,instruction 0,instruction 1] state
  refine ⟨?_,?_,?_⟩
  · intro event member; cases member
  · intro event member
    change event ∈ [⟨true,state.machine.readX 6 true+19616,8⟩] at member
    rw [List.mem_singleton.mp member]
    simpa only [FragmentV1Machine.AccessAllowed,Word.exec,FragmentV1Machine.written,Arm64.Conformance.stores,List.any_nil,Bool.or_false] using home
  · apply no_access_safe
    intro i member raw
    cases List.mem_singleton.mp member
    rfl

theorem setup_decodes (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+304)
    (placed : Placed (after 3).words state.entry.input.imageBase state.machine.mem) : Word.Decodes setup state := by
  have size : (after 3).words.length = 6105 := word_count 4
  have entry : Arm64.decode (state.machine.mem.readLE state.machine.pc 4) = some (.branch false 17136) := by
    rw [pc,show (304 : Addr) = BitVec.ofNat 64 (4*76) by rfl,placed 76 (by omega)]
    simpa only [getElem!_pos (after 3).words 76 (by omega)] using global_entry_pin
  refine ⟨entry,?_,?_,trivial⟩
  · change Arm64.decode (state.machine.mem.readLE (state.machine.pc+17136) 4) = some (instruction 0)
    have position : state.machine.pc+17136 = state.entry.input.imageBase+BitVec.ofNat 64 (4*4360) := by rw [pc]; bv_omega
    rw [position,placed 4360 (by omega)]
    simpa only [Nat.add_zero,getElem!_pos (after 3).words 4360 (by omega)] using gap_decode 0 (by decide)
  · change Arm64.decode ((Arm64.execMemory state.machine true .x 1 6 (.offset 19616)).mem.readLE
        (state.machine.pc+17136+4) 4) = some (instruction 1)
    have kept : (Arm64.execMemory state.machine true .x 1 6 (.offset 19616)).mem = state.machine.mem := by
      simp [Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.State.writeX]
    have position : state.machine.pc+17136+4 = state.entry.input.imageBase+BitVec.ofNat 64 (4*4361) := by rw [pc]; bv_omega
    rw [kept,position,placed 4361 (by omega)]
    simpa only [getElem!_pos (after 3).words 4361 (by omega)] using gap_decode 1 (by decide)

#print axioms setup_decodes
end SDscan.Split.Line
