import SDscan.Split.Line.ScalarVisits
import SDscan.Split.Line.Source

/-! [inferred] Fetch the quoted scalar trace from the actual predecessor
image. A source with zero holes needs no global intentions array.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — recover the real scalar prefix being substituted.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

local instance : Inhabited Arm64.Instr := ⟨.branch false 0⟩

theorem global_source_pin : (List.range 8).all (fun i =>
    decide (Arm64.decode ((before 3).words[76+i]!) = some (scalarInstruction i))) = true := by
  decide +kernel

theorem scalar_member (offset : Nat) (bound : offset < 8) : scalarInstruction offset ∈ sourceCode.toList := by
  have inside : offset < sourceCode.size := bound
  simpa only [scalarInstruction,getElem!_pos sourceCode offset inside] using Array.getElem_mem_toList inside

theorem scalar_path_decodes (offsets : List Nat) (state : FragmentV1Machine.State)
    (bound : ∀ offset ∈ offsets, offset < 8)
    (placed : Placed (before 3).words state.entry.input.imageBase state.machine.mem)
    (follows : ScalarFollows (state.entry.input.imageBase+304) offsets state.machine) :
    Word.Decodes (offsets.map scalarInstruction) state := by
  induction offsets generalizing state with
  | nil => trivial
  | cons offset rest ih =>
    have firstBound := bound offset (by simp)
    have address : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*(76+offset)) := by
      rw [follows.1]
      simp only [Nat.mul_add,BitVec.ofNat_add]
      bv_omega
    have size : (before 3).words.length = 6105 := word_count 3
    have indexBound : 76+offset < (before 3).words.length := by omega
    have pin := of_decide_eq_true (List.all_eq_true.mp global_source_pin offset (List.mem_range.mpr firstBound))
    rw [getElem!_pos (before 3).words (76+offset) indexBound] at pin
    have fetched : Arm64.decode (state.machine.mem.readLE state.machine.pc 4) = some (scalarInstruction offset) := by
      rw [address,placed _ indexBound]
      exact pin
    refine ⟨fetched,ih (Word.exec (scalarInstruction offset) state) (fun i member => bound i (by simp [member])) ?_ follows.2⟩
    change Placed (before 3).words state.entry.input.imageBase (Arm64.exec (scalarInstruction offset) state.machine).mem
    rw [(source_frames _ (scalar_member offset firstBound) state.machine).1]
    exact placed

theorem scalar_bitmap : (List.range 8).all (fun i =>
    decide ((before 3).codeBitmap[76+i]? = some true)) = true := by decide +kernel

theorem scalar_codePC (base : Addr) (offset : Nat) (bound : offset < 8)
    (aligned : base.toNat%4 = 0) (nowrap : base.toNat+24420 ≤ 2^64) :
    CodePC (before 3).words (before 3).codeBitmap base (base+BitVec.ofNat 64 (4*(76+offset))) := by
  have value : (base+BitVec.ofNat 64 (4*(76+offset))).toNat = base.toNat+4*(76+offset) := Lower.add_toNat _ _ (by omega)
  have words : (before 3).words.length = 6105 := word_count 3
  have index : (base.toNat+4*(76+offset)-base.toNat)/4 = 76+offset := by omega
  have bitmap := of_decide_eq_true (List.all_eq_true.mp scalar_bitmap offset (List.mem_range.mpr bound))
  simp only [CodePC,InsideImage,value,words,index]
  exact ⟨by omega,⟨by omega,by omega⟩,bitmap⟩

theorem scalar_path_inCode (offsets : List Nat) (state : FragmentV1Machine.State)
    (bound : ∀ offset ∈ offsets, offset < 8)
    (aligned : state.entry.input.imageBase.toNat%4 = 0)
    (nowrap : state.entry.input.imageBase.toNat+24420 ≤ 2^64)
    (follows : ScalarFollows (state.entry.input.imageBase+304) offsets state.machine) :
    Word.InCode (before 3).toArtifact (offsets.map scalarInstruction) state := by
  induction offsets generalizing state with
  | nil => trivial
  | cons offset rest ih =>
    have address : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*(76+offset)) := by
      rw [follows.1]
      simp only [Nat.mul_add,BitVec.ofNat_add]
      bv_omega
    refine ⟨?_,ih (Word.exec (scalarInstruction offset) state) (fun i member => bound i (by simp [member])) aligned nowrap follows.2⟩
    rw [address]
    exact scalar_codePC _ offset (bound offset (by simp)) aligned nowrap

theorem scalar_loop_decodes (steps : Nat) (atEnd : Bool) (state : FragmentV1Machine.State)
    (placed : Placed (before 3).words state.entry.input.imageBase state.machine.mem)
    (follows : ScalarFollows (state.entry.input.imageBase+304) (scalarLoopVisits steps atEnd) state.machine) :
    Word.Decodes (scalarLoopCode steps atEnd) state := by
  rw [←scalar_loop_visit_code]
  exact scalar_path_decodes _ state (scalar_loop_visits_bound steps atEnd) placed follows

#print axioms scalar_loop_decodes
end SDscan.Split.Line
