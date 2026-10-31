import SDscan.Split.InlineIdent.ScalarHelper.LetterBridge

/-! [inferred] One scalar hyphen test either advances by one or stops at the continuation.
-- @ref LLP 0002.003#34-producers — choose the actual letter band from the loaded next byte.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarHyphenPathIndices (band : Nat) :=
  scalarHyphenIndices++scalarLetterPlan band++(if scalarLetterAccepts band then [1886,1887,1888] else [])

theorem scalar_hyphen_path_pin (band : Nat) (bound : band < 5) :
    (scalarHyphenPathIndices band).map scalarGet =
      scalarHyphenPrefix++(scalarLetterPlan band).map atScalarLetter++
        (if scalarLetterAccepts band then scalarAdvanceCode else []) := by
  simp only [scalarHyphenPathIndices,List.map_append,scalar_hyphen_indices_pin,scalar_letter_indices_pin band bound]
  split <;> simp_all only [scalar_advance_source_pin,List.map_nil]

theorem scalar_hyphen_path_cursor (s : FragmentV1Machine.State) (band : Nat) (bound : band < 5)
    (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64) :
    (Word.execute ((scalarHyphenPathIndices band).map scalarGet) s).machine.x 11 =
      if scalarLetterAccepts band then s.machine.x 11+1 else s.machine.x 11 := by
  let p := (Word.execute scalarHyphenPrefix s).machine
  let q := Lower.execList ((scalarLetterPlan band).map atScalarLetter) p
  have prefixCursor : p.x 11 = s.machine.x 11 := scalar_hyphen_prefix_cursor s nowrap
  have nextCursor : q.x 11 = s.machine.x 11 := (scalar_letter_frame band bound p 11 (by decide) (by decide)).trans prefixCursor
  have machine : Lower.execList scalarHyphenPrefix s.machine = p := (Word.execute_machine _ s).symm
  rw [scalar_hyphen_path_pin band bound,Word.execute_machine,Lower.execList_append,Lower.execList_append,machine]
  cases accepted : scalarLetterAccepts band
  · simpa only [accepted,↓reduceIte,Bool.false_eq_true,ite_false,Lower.execList_nil] using nextCursor
  · simpa only [accepted,↓reduceIte,Bool.false_eq_true,ite_false] using (scalar_advance_cursor q).trans (congrArg (fun value : Addr => value+1) nextCursor)

theorem scalar_hyphen_path_pc (base : Addr) (s : FragmentV1Machine.State) (band : Nat) (bound : band < 5)
    (pc : s.machine.pc = base+7328) (active : s.machine.x 11 < s.machine.x 10)
    (notWord : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = false)
    (hyphen : (scalarCurrent s).setWidth 64 = 45) (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64)
    (guard : ScalarLetterGuard ((Word.execute scalarHyphenPrefix s).machine.x 13) band) :
    (Word.execute ((scalarHyphenPathIndices band).map scalarGet) s).machine.pc =
      if scalarLetterAccepts band then base+7328 else base+7556 := by
  let p := (Word.execute scalarHyphenPrefix s).machine
  let q := Lower.execList ((scalarLetterPlan band).map atScalarLetter) p
  have prefixPC : p.pc = base+7480 := by
    change (Word.execute scalarHyphenPrefix s).machine.pc = base+7480
    rw [scalar_hyphen_prefix_pc s nowrap active notWord hyphen,pc]
    bv_omega
  have letters := scalar_letter_paths band bound base p guard prefixPC
  have machine : Lower.execList scalarHyphenPrefix s.machine = p := (Word.execute_machine _ s).symm
  rw [scalar_hyphen_path_pin band bound,Word.execute_machine,Lower.execList_append,Lower.execList_append,machine]
  cases accepted : scalarLetterAccepts band
  · have final : BitVec.ofNat 64 (4*1889) = (7556 : Addr) := rfl
    simpa only [accepted,↓reduceIte,Bool.false_eq_true,ite_false,Lower.execList_nil,scalarLetterStop,final] using letters.2
  · simp only [accepted,↓reduceIte,Bool.false_eq_true,ite_false]
    rw [scalar_advance_pc,letters.2]
    simp only [scalarLetterStop,accepted,↓reduceIte,Bool.false_eq_true,ite_false]
    bv_omega

#print axioms scalar_hyphen_path_cursor
end SDscan.Split.InlineIdent.ScalarHelper
