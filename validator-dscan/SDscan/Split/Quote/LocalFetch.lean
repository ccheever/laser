import SDscan.Split.Quote.Access
import SDscan.Split.Quote.Placement

/-! [inferred] Sparse local fetch witnesses use only real visited words.
Nothing claims that an undecodable zero hole has an instruction intention.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — every local PC is checked against the exact placed image.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

 def At : List Nat → FragmentV1Machine.State → Prop
  | [],_ => True
  | i::rest,state => state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*i) ∧
    At rest (Word.exec (vector i) state)

 theorem target_code_pc (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (i : Nat) (bound : i < 4423) :
    CodePC (after 2).words (after 2).codeBitmap state.entry.input.imageBase
      (state.entry.input.imageBase+BitVec.ofNat 64 (4*i)) := by
  have words : (after 2).words.length = 6105 := word_count 3
  have sum := Lower.add_toNat state.entry.input.imageBase (4*i) (by have := runtime.nowrap; rw [words] at this; omega)
  have index : (state.entry.input.imageBase.toNat+4*i-state.entry.input.imageBase.toNat)/4 = i := by omega
  refine ⟨?_,?_,?_⟩
  · rw [sum,Nat.add_mod,runtime.aligned]
    simp
  · rw [InsideImage,sum,words]
    omega
  · rw [sum,index]
    change (List.replicate 4423 true ++ List.replicate (6105-4423) false)[i]? = some true
    rw [List.getElem?_append_left (by simpa using bound)]
    simp only [List.getElem?_replicate,bound,ite_true]

 theorem vector_fetch (indices : List Nat) (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (safe : Word.Safe (vectorPath indices) state) (atPC : At indices state)
    (bounds : ∀ i ∈ indices, 4392 ≤ i ∧ i < 4423) :
    Word.Decodes (vectorPath indices) state ∧ Word.InCode (after 2).toArtifact (vectorPath indices) state := by
  induction indices generalizing state with
  | nil => exact ⟨trivial,trivial⟩
  | cons i rest ih =>
    have localBound := bounds i (List.mem_cons_self ..)
    have wordBound : i < (after 2).words.length := by rw [show (after 2).words.length = 6105 from word_count 3]; omega
    have decode : Arm64.decode (state.machine.mem.readLE state.machine.pc 4) = some (vector i) := by
      rw [atPC.1,runtime.placed i wordBound]
      have actual := vector_image i localBound.1 localBound.2
      rw [getElem!_pos (after 2).words i wordBound] at actual
      exact actual
    have tail := ih (Word.exec (vector i) state) (runtime.after _ safe.1) safe.2 atPC.2
      (fun j member => bounds j (List.mem_cons_of_mem i member))
    exact ⟨⟨decode,tail.1⟩,⟨atPC.1 ▸ target_code_pc state runtime i localBound.2,tail.2⟩⟩

 def straight : Arm64.Instr → Bool
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => false
  | _ => true

 theorem straight_pc (instruction : Arm64.Instr) (yes : straight instruction = true) (state : FragmentV1Machine.State) :
    (Word.exec instruction state).machine.pc = state.machine.pc+4 := by
  cases instruction <;> first | rfl | contradiction

 def sequence (start : Nat) : Nat → List Nat
  | 0 => []
  | n+1 => start::sequence (start+1) n

 theorem sequence_at (start count : Nat) (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*start))
    (linear : ∀ i ∈ sequence start count, straight (vector i) = true) :
    At (sequence start count) state := by
  induction count generalizing start state with
  | zero => trivial
  | succ count ih =>
    refine ⟨pc,?_⟩
    apply ih (start+1) (Word.exec (vector start) state)
    · rw [straight_pc _ (linear start (List.mem_cons_self ..)),pc]
      change (state.entry.input.imageBase+BitVec.ofNat 64 (4*start))+4 =
        state.entry.input.imageBase+BitVec.ofNat 64 (4*(start+1))
      simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
    · intro i member
      exact linear i (List.mem_cons_of_mem start member)

 theorem classify_at (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4398)) :
    At [4398,4399,4400,4401,4402,4403,4404,4405,4406] state := by
  apply sequence_at 4398 9 state pc
  have check : (sequence 4398 9).all (fun i => straight (vector i)) = true := by decide +kernel
  exact List.all_eq_true.mp check

 theorem classify_fetched (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4398))
    (permission : AccessAllowed state ⟨true,state.machine.x 1+state.machine.x 11,16⟩) :
    Word.Decodes classify state ∧ Word.InCode (after 2).toArtifact classify state := by
  apply vector_fetch _ state runtime (classify_safe state permission) (classify_at state pc)
  intro i member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> constructor <;> decide

#print axioms classify_fetched
end SDscan.Split.Quote
