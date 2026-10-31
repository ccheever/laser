import SDscan.Split.Quote.TargetPath
import SDscan.Split.Quote.GuardSetup

/-! [inferred] The patched entry branch and vector setup form an actual
seven-instruction path from 3669 to 4398, using the supplied initialized
descriptor-word permission and preserving the logical cursor and limit.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — fetch the physical substitution entry and setup.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def jump : Arm64.Instr := .branch false 2892
def entryReady : List Arm64.Instr := [jump]++ready

theorem jump_path (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669)) :
    TargetPath [jump] state := by
  have bound : 3669 < (after 2).words.length := by rw [show (after 2).words.length = 6105 from word_count 3]; decide
  have decoded : Arm64.decode (state.machine.mem.readLE state.machine.pc 4) = some jump := by
    rw [pc,runtime.placed 3669 bound]
    have actual := entry_image_pin
    rw [getElem!_pos (after 2).words 3669 bound] at actual
    exact actual
  apply targetPath_of_checked
  · exact ⟨decoded,trivial⟩
  · simp [jump,Word.Safe,Lower.accesses]
  · exact ⟨pc ▸ target_code_pc state runtime 3669 (by decide),trivial⟩
  · decide +kernel

theorem entry_ready_path (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (inside : state.machine.x 11 < state.machine.x 9)
    (permission : FragmentV1Machine.AccessAllowed state ⟨true,state.machine.x 6+0x47c8,8⟩) :
    TargetPath entryReady state := by
  have first := jump_path state runtime pc
  let b := Word.execute [jump] state
  have bPC : b.machine.pc = b.entry.input.imageBase+BitVec.ofNat 64 (4*4392) := by
    change state.machine.pc+2892 = state.entry.input.imageBase+BitVec.ofNat 64 (4*4392)
    rw [pc]
    bv_omega
  have bPermission : FragmentV1Machine.AccessAllowed b ⟨true,b.machine.x 6+0x47c8,8⟩ := by
    have ro : ∀ instruction ∈ [jump], readOnly instruction = true := by
      have checked : [jump].all readOnly = true := by decide +kernel
      exact List.all_eq_true.mp checked
    apply (allowed_readOnly [jump] ro state _).mpr
    exact permission
  have safe := ready_safe b bPermission
  have fetched := ready_fetched b (first.runtime _ _ runtime) bPC inside bPermission
  have last : TargetPath ready b := targetPath_of_checked ready b fetched.1 safe fetched.2 (by decide +kernel)
  exact first.append [jump] ready state last

#print axioms entry_ready_path
end SDscan.Split.Quote
