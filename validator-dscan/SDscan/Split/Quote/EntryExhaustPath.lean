import SDscan.Split.Quote.EntryPath
import SDscan.Split.Quote.ExhaustControl

/-! [inferred] An already exhausted cursor follows the entry branch and the
two-word guard directly to 3719, without any descriptor or vector load.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — certify the no-load exhausted entry.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def entryExhaust : List Arm64.Instr := [jump]++vectorPath [4392,4393]

theorem entry_exhaust_path (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669)) :
    TargetPath entryExhaust state := by
  have first := jump_path state runtime pc
  let b := Word.execute [jump] state
  have bPC : b.machine.pc = b.entry.input.imageBase+BitVec.ofNat 64 (4*4392) := by
    change state.machine.pc+2892 = state.entry.input.imageBase+BitVec.ofNat 64 (4*4392)
    rw [pc]
    bv_omega
  have atPC : At [4392,4393] b := by
    simp [At,vector,regions,Word.exec,Arm64.execAdd,Arm64.State.write,Arm64.State.writeX,bPC,BitVec.add_assoc]
  have safe : Word.Safe (vectorPath [4392,4393]) b := by simp [vectorPath,vector,regions,Word.Safe,Lower.accesses]
  have fetched : Word.Decodes (vectorPath [4392,4393]) b ∧ Word.InCode (after 2).toArtifact (vectorPath [4392,4393]) b := by
    apply vector_fetch _ b (first.runtime _ _ runtime) safe atPC
    intro i member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> constructor <;> decide
  have last := targetPath_of_checked (vectorPath [4392,4393]) b fetched.1 safe fetched.2 (by decide +kernel)
  exact first.append _ _ state last

theorem entry_exhaust_pc (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (done : state.machine.x 9 ≤ state.machine.x 11) :
    (Word.execute entryExhaust state).machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3719) := by
  rw [Word.execute_machine,entryExhaust,execList_append,execList_cons,execList_nil]
  rw [guard_exhausted (Arm64.exec jump state.machine) done]
  change state.machine.pc+2892-2692 = _
  rw [pc]
  bv_omega

#print axioms entry_exhaust_path
end SDscan.Split.Quote
