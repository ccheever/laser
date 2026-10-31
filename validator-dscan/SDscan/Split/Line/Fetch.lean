import SDscan.Split.Line.LoopVisits
import SDscan.Fetch

/-! [observed] The finite pin checks actual image words, separately from
the chunk-getter pins. [inferred] Read-only execution retains their placement.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — fetch the actual visited words from placed machine memory.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

local instance : Inhabited Arm64.Instr := ⟨.branch false 0⟩

theorem global_gap_pin : (List.range 16).all (fun i =>
    decide (Arm64.decode ((after 3).words[4360+i]!) = some (instruction i))) = true := by
  decide +kernel

theorem global_entry_pin : Arm64.decode ((after 3).words[76]!) = some (.branch false 17136) := by
  decide +kernel

theorem gap_decode (offset : Nat) (bound : offset < 16) :
    Arm64.decode ((after 3).words[4360+offset]!) = some (instruction offset) :=
  of_decide_eq_true (List.all_eq_true.mp global_gap_pin offset (List.mem_range.mpr bound))

theorem gap_member (offset : Nat) (bound : offset < 16) : instruction offset ∈ gapCode.toList := by
  have inside : offset < gapCode.size := bound
  simpa only [instruction,getElem!_pos gapCode offset inside] using Array.getElem_mem_toList inside

theorem execute_calculate (code : List Instr) (state : FragmentV1Machine.State) :
    (Word.execute code state).machine = calculate code state.machine := by
  induction code generalizing state with
  | nil => rfl
  | cons instruction rest ih => exact ih (Word.exec instruction state)

theorem gap_path_decodes (offsets : List Nat) (state : FragmentV1Machine.State)
    (bound : ∀ offset ∈ offsets, offset < 16)
    (placed : Placed (after 3).words state.entry.input.imageBase state.machine.mem)
    (follows : Follows (state.entry.input.imageBase+17440) offsets state.machine) :
    Word.Decodes (offsets.map instruction) state := by
  induction offsets generalizing state with
  | nil => trivial
  | cons offset rest ih =>
    have firstBound := bound offset (by simp)
    have address : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*(4360+offset)) := by
      have position := follows.1
      rw [position]
      simp only [Nat.mul_add,BitVec.ofNat_add]
      bv_omega
    have indexBound : 4360+offset < (after 3).words.length := by change 4360+offset < (imageAt 4).words.length; rw [word_count]; omega
    have fetched : Arm64.decode (state.machine.mem.readLE state.machine.pc 4) = some (instruction offset) := by
      rw [address,placed _ indexBound]
      have pin := gap_decode offset firstBound
      rw [getElem!_pos (after 3).words (4360+offset) indexBound] at pin
      exact pin
    refine ⟨fetched,ih (Word.exec (instruction offset) state) (fun i member => bound i (by simp [member])) ?_ follows.2⟩
    change Placed (after 3).words state.entry.input.imageBase (Arm64.exec (instruction offset) state.machine).mem
    rw [(gap_frame _ (gap_member offset firstBound) state.machine).1]
    exact placed

theorem loop_decodes (blocks : Nat) (state : FragmentV1Machine.State)
    (placed : Placed (after 3).words state.entry.input.imageBase state.machine.mem)
    (follows : Follows (state.entry.input.imageBase+17440) (loopVisits blocks) state.machine) :
    Word.Decodes (loopCode blocks) state := by
  rw [←loop_visit_code]
  exact gap_path_decodes _ state (loop_visits_bound blocks) placed follows

theorem gap_bitmap : (List.range 16).all (fun i =>
    decide ((after 3).codeBitmap[4360+i]? = some true)) = true := by decide +kernel

theorem gap_codePC (base : Addr) (offset : Nat) (bound : offset < 16)
    (aligned : base.toNat%4 = 0)
    (nowrap : base.toNat+24420 ≤ 2^64) :
    CodePC (after 3).words (after 3).codeBitmap base (base+BitVec.ofNat 64 (4*(4360+offset))) := by
  have value : (base+BitVec.ofNat 64 (4*(4360+offset))).toNat = base.toNat+4*(4360+offset) :=
    Lower.add_toNat _ _ (by omega)
  have words : (after 3).words.length = 6105 := word_count 4
  have index : (base.toNat+4*(4360+offset)-base.toNat)/4 = 4360+offset := by omega
  have bitmap := of_decide_eq_true (List.all_eq_true.mp gap_bitmap offset (List.mem_range.mpr bound))
  simp only [CodePC,InsideImage,value,words,index]
  refine ⟨?_,⟨by omega,by omega⟩,bitmap⟩
  omega

theorem gap_path_inCode (offsets : List Nat) (state : FragmentV1Machine.State)
    (bound : ∀ offset ∈ offsets, offset < 16)
    (aligned : state.entry.input.imageBase.toNat%4 = 0)
    (nowrap : state.entry.input.imageBase.toNat+24420 ≤ 2^64)
    (follows : Follows (state.entry.input.imageBase+17440) offsets state.machine) :
    Word.InCode (after 3).toArtifact (offsets.map instruction) state := by
  induction offsets generalizing state with
  | nil => trivial
  | cons offset rest ih =>
    have address : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*(4360+offset)) := by
      rw [follows.1]
      simp only [Nat.mul_add,BitVec.ofNat_add]
      bv_omega
    refine ⟨?_,ih (Word.exec (instruction offset) state) (fun i member => bound i (by simp [member])) aligned nowrap follows.2⟩
    rw [address]
    exact gap_codePC _ offset (bound offset (by simp)) aligned nowrap

theorem loop_inCode (blocks : Nat) (state : FragmentV1Machine.State)
    (aligned : state.entry.input.imageBase.toNat%4 = 0)
    (nowrap : state.entry.input.imageBase.toNat+24420 ≤ 2^64)
    (follows : Follows (state.entry.input.imageBase+17440) (loopVisits blocks) state.machine) :
    Word.InCode (after 3).toArtifact (loopCode blocks) state := by
  rw [←loop_visit_code]
  exact gap_path_inCode _ state (loop_visits_bound blocks) aligned nowrap follows

#print axioms global_gap_pin
#print axioms loop_decodes
end SDscan.Split.Line
