import SDscan.Split.HelperIdent.ScalarDecision

/-! [inferred] Scalar loop framing and one-byte least-boundary induction laws.
-- @ref LLP 0002.003#34-producers — compare scans at a common least boundary while retaining private frame separation.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem scalar_guard_segment (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+(7328#64)) :
    ScalarSegment s scalarGuard (if (s.machine.x 10).toNat ≤ (s.machine.x 11).toNat then 1889 else 1835) := by
  have fields := scalar_guard_fields s.machine
  refine ⟨scalar_guard_located s pc,scalar_main_allowed.1,?_,?_,?_,?_⟩
  · exact SClean.RegisterPath.execute scalarGuard 6 s (by decide +kernel)
  · rw [Word.execute_machine]; exact fields.1
  · rw [Word.execute_machine]; exact fields.2.1
  · rw [Word.execute_machine,fields.2.2.2,pc]
    split <;> simp only [↓reduceIte,BitVec.add_assoc] <;> rfl

theorem least_one {keep : Nat → Bool} {start limit result : Nat}
    (one : keep start = true) (rest : LeastBoundary keep (start+1) limit result) :
    LeastBoundary keep start limit result := by
  refine ⟨by have := rest.1; omega,rest.2.1,?_,rest.2.2.2⟩
  intro i lower upper
  by_cases same : i = start
  · rw [same]; exact one
  · exact rest.2.2.1 i (by omega) upper

theorem least_congr_bounded {left right : Nat → Bool} {start limit result bound : Nat}
    (same : ∀ i, i ≤ bound → left i = right i) (bounded : result ≤ bound)
    (least : LeastBoundary left start limit result) : LeastBoundary right start limit result := by
  refine ⟨least.1,least.2.1,?_,?_⟩
  · intro i lower upper
    rw [←same i (by omega)]
    exact least.2.2.1 i lower upper
  · intro upper
    rw [←same result bounded]
    exact least.2.2.2 upper

theorem scalar_code_input (run : Run 0) (s : FragmentV1Machine.State) (code : List Arm64.Instr)
    (located : Word.Located SShape.shapedImage code s) (allowed : code.all scalarAllowed = true)
    (base : s.machine.x 6 = run.a.frames) :
    ∀ k, k < run.a.n+64 → byteAt (Word.execute code s).machine.mem run.a.source k = byteAt s.machine.mem run.a.source k :=
  frameOnly_input run code s base (scalar_frame_only code allowed) (source_reserved code s located)

theorem scalar_code_slot (run : Run 0) (s : FragmentV1Machine.State) (code : List Arm64.Instr)
    (located : Word.Located SShape.shapedImage code s) (allowed : code.all scalarAllowed = true)
    (base : s.machine.x 6 = run.a.frames) (offset : Nat) (selected : offset ∈ [8424,8432,8960]) :
    (Word.execute code s).machine.mem.readLE (s.machine.x 6+BitVec.ofNat 64 offset) 8 =
      s.machine.mem.readLE (s.machine.x 6+BitVec.ofNat 64 offset) 8 := by
  have bounds : offset%8 = 0 ∧ offset+8 ≤ 25904 := by
    simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at selected
    rcases selected with rfl | rfl | rfl <;> decide
  apply slot_read (s.machine.x 6) offset bounds.1 bounds.2 code s rfl (by rw [base]; exact run.entry.frameNoWrap) ?_
    (source_reserved code s located)
  apply List.all_eq_true.mpr
  intro i member
  have properties := scalar_allowed_frame i (List.all_eq_true.mp allowed i member)
  simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at selected
  rcases selected with rfl | rfl | rfl
  · exact properties.2.1
  · exact properties.2.2.1
  · exact properties.2.2.2

structure ScalarLoopResult (run : Run 0) (s : FragmentV1Machine.State) (code : List Arm64.Instr) (stop : Nat) : Prop where
  located : Word.Located SShape.shapedImage code s
  allowed : code.all scalarAllowed = true
  base : (Word.execute code s).machine.x 6 = s.machine.x 6
  limit : (Word.execute code s).machine.x 10 = s.machine.x 10
  cursor : ((Word.execute code s).machine.x 11).toNat = stop
  pc : (Word.execute code s).machine.pc = s.entry.input.imageBase+(7556#64)
  least : LeastBoundary (identKeep s.machine.mem run.a.source) (s.machine.x 11).toNat (s.machine.x 10).toNat stop
  bound : stop ≤ run.a.n

#print axioms scalar_guard_segment
end SDscan.Split.HelperIdent
