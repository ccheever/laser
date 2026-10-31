import SDscan.Split.Line.LocalSafe

/-! [inferred] Safety composes along the same repeated path whose cursor
and fetch trace were proved in Scan and LoopVisits.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — all safety clauses concern one actual instruction list.
-/
namespace SDscan.Split.Line
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem loop_safe (blocks : Nat) (a : EntryInput) (memory : Mem) (result : Nat)
    (resultBound : result ≤ a.n) (found : ScanSpec.byteAt memory a.source result = 10)
    (state : FragmentV1Machine.State) (area : SourceArea a state) (start : Nat)
    (inside : start ≤ result) (count : (result-start)/16 = blocks)
    (before : ∀ i, start ≤ i → i < result → ScanSpec.byteAt memory a.source i ≠ 10)
    (bytes : state.machine.mem = memory) (pointer : state.machine.x 1 = a.source)
    (cursor : state.machine.x 13 = BitVec.ofNat 64 start)
    (constant : state.machine.v 1 = Showcase.splat 10) : Word.Safe (loopCode blocks) state := by
  induction blocks generalizing state start with
  | zero => exact hit_safe a state area start (by omega) pointer cursor
  | succ blocks ih =>
    have advance : start+16 ≤ result := by omega
    have addressEq : address state.machine = a.source+BitVec.ofNat 64 start := by rw [address,pointer,cursor]
    have empty : mask state.machine.mem (address state.machine) = 0 := by
      rw [bytes,addressEq]
      apply (mask_zero _ _).mpr
      intro i hi
      have kept := before (start+i) (by omega) (by omega)
      simpa only [ScanSpec.byteAt,BitVec.ofNat_add,BitVec.add_assoc] using kept
    rw [loopCode,Word.safe_append]
    refine ⟨miss_safe a state area start (by omega) pointer cursor,?_⟩
    let next := Word.execute miss state
    have raw : next.machine = calculate miss state.machine := execute_calculate miss state
    have framed := code_frame miss (fun i member => gap_frame i (miss_member i member)) state.machine
    have repeated := miss_constant state.machine constant empty
    have nextCursor : next.machine.x 13 = BitVec.ofNat 64 (start+16) := by
      rw [raw,miss_result state.machine constant empty]
      simp +decide [gathered,Arm64.State.writeX,Arm64.State.writeV,cursor,BitVec.ofNat_add]
    have nextBytes : next.machine.mem = memory := by rw [raw,framed.1,bytes]
    have nextPointer : next.machine.x 1 = a.source := by rw [raw,repeated.2,pointer]
    have nextConstant : next.machine.v 1 = Showcase.splat 10 := by rw [raw,repeated.1]
    exact ih next (area.execute a state miss) (start+16) advance (by omega)
      (fun i lo hi => before i (by omega) hi) nextBytes nextPointer nextCursor nextConstant

#print axioms loop_safe
end SDscan.Split.Line
