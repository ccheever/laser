import SDscan.Split.Line.Scalar

/-! [inferred] Complete scalar-loop result and comparison with the vector
cursor. The local theorem requires the actual descriptor and bounded cursor;
recovering them from a whole Run is a separate obligation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — do not promote a local loop specification to whole-program refinement.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def scalarLoopCode : Nat → Bool → List Instr
  | 0,atEnd => if atEnd then scalarEnd else scalarHit
  | steps+1,atEnd => scalarMiss ++ scalarLoopCode steps atEnd

theorem scalar_loop_result (steps : Nat) (memory : Mem) (source : Addr) (limit result : Nat)
    (limitBound : limit < 2^64) (resultBound : result ≤ limit)
    (found : ScanSpec.byteAt memory source result = 10)
    (state : Arm64.State) (start : Nat)
    (inside : start ≤ result) (count : result-start = steps)
    (before : ∀ i, start ≤ i → i < result → ScanSpec.byteAt memory source i ≠ 10)
    (bytes : state.mem = memory) (pointer : descriptor state = source)
    (cursor : state.x 13 = BitVec.ofNat 64 start) (bound : state.x 9 = BitVec.ofNat 64 limit) :
    (calculate (scalarLoopCode steps (decide (result = limit))) state).x 13 = BitVec.ofNat 64 result ∧
    (calculate (scalarLoopCode steps (decide (result = limit))) state).pc = state.pc+32 := by
  induction steps generalizing state start with
  | zero =>
    have equal : start = result := by omega
    subst start
    by_cases atEnd : result = limit
    · simp only [scalarLoopCode,atEnd,decide_true,↓reduceIte]
      have outside : state.x 9 ≤ state.x 13 := by rw [cursor,bound,atEnd]; exact BitVec.le_refl _
      have final := scalar_end state outside
      exact ⟨(congrFun final.2.1 13).trans (cursor.trans (congrArg (BitVec.ofNat 64) atEnd)),final.1⟩
    · simp only [scalarLoopCode,atEnd,decide_false,↓reduceIte]
      have actualInside : state.x 13 < state.x 9 := by
        rw [cursor,bound]
        simp only [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show result < 2^64 by omega),
          Nat.mod_eq_of_lt limitBound]
        omega
      have actualFound : scalarByte state = 10 := by rw [scalarByte,pointer,cursor,bytes]; exact found
      have final := scalar_hit state actualInside actualFound
      exact ⟨final.2.1.trans cursor,final.1⟩
  | succ steps ih =>
    have less : start < result := by omega
    have actualInside : state.x 13 < state.x 9 := by
      rw [cursor,bound]
      simp only [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show start < 2^64 by omega),
        Nat.mod_eq_of_lt limitBound]
      omega
    have actualAbsent : scalarByte state ≠ 10 := by
      rw [scalarByte,pointer,cursor,bytes]
      exact before start (Nat.le_refl _) less
    have advance := scalar_miss state actualInside actualAbsent
    let next := calculate scalarMiss state
    have nextPointer : descriptor next = source := by
      change next.mem.readLE (next.x 6+19616) 8 = source
      rw [advance.2.2.1,advance.2.2.2.2]
      exact pointer
    have nextCursor : next.x 13 = BitVec.ofNat 64 (start+1) := by
      rw [advance.2.1,cursor,BitVec.ofNat_add]
      rfl
    have final := ih next (start+1) (by omega) (by omega) (fun i lo hi => before i (by omega) hi)
      (advance.2.2.1.trans bytes) nextPointer nextCursor (advance.2.2.2.1.trans bound)
    rw [scalarLoopCode,calculate_append]
    exact ⟨final.1,final.2.trans (congrArg (fun pc : Addr => pc+32) advance.1)⟩

#print axioms scalar_loop_result
end SDscan.Split.Line
