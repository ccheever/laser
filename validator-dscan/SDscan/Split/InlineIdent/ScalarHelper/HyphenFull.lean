import SDscan.Split.InlineIdent.ScalarHelper.HyphenPath

/-! [inferred] Physical paths and preserved caller registers for a full scalar hyphen step.
-- @ref LLP 0002.003#34-producers — compose opaque local equations rather than evaluate a whole trace.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_hyphen_path_gp (s : FragmentV1Machine.State) (band : Nat) (bound : band < 5)
    (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64) (r : Fin 31)
    (absent : r.val ∉ [0,1,11,12,13,17,30]) :
    (Word.execute ((scalarHyphenPathIndices band).map scalarGet) s).machine.x r = s.machine.x r := by
  let p := (Word.execute scalarHyphenPrefix s).machine
  let q := Lower.execList ((scalarLetterPlan band).map atScalarLetter) p
  have preserved : p.x r = s.machine.x r := scalar_hyphen_prefix_gp s nowrap r (by simp_all)
  have r1 : r.val ≠ 1 := by simp_all
  have r0 : r.val ≠ 0 := by simp_all
  have r11 : r.val ≠ 11 := by simp_all
  have afterLetter : q.x r = s.machine.x r := (scalar_letter_frame band bound p r r0 r1).trans preserved
  have afterAdvance : (Lower.execList scalarAdvanceCode q).x r = q.x r :=
    scalar_frame_list [0,11] scalarAdvanceCode (by decide +kernel) q r (by simp [r0,r11])
  have machine : Lower.execList scalarHyphenPrefix s.machine = p := (Word.execute_machine _ s).symm
  rw [scalar_hyphen_path_pin band bound,Word.execute_machine,Lower.execList_append,Lower.execList_append,machine]
  cases accepted : scalarLetterAccepts band
  · simpa only [accepted,↓reduceIte,Bool.false_eq_true,ite_false,Lower.execList_nil] using afterLetter
  · simpa only [accepted,↓reduceIte,Bool.false_eq_true,ite_false] using afterAdvance.trans afterLetter

theorem scalar_hyphen_path_follows (base : Addr) (s : FragmentV1Machine.State) (band : Nat) (bound : band < 5)
    (pc : s.machine.pc = base+7328) (active : s.machine.x 11 < s.machine.x 10)
    (notWord : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = false)
    (hyphen : (scalarCurrent s).setWidth 64 = 45) (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64)
    (lookActive : s.machine.x 11+1 < s.machine.mem.readLE (s.machine.x 6+0x20f0) 8)
    (guard : ScalarLetterGuard ((Word.execute scalarHyphenPrefix s).machine.x 13) band) :
    Follows scalarGet base (scalarHyphenPathIndices band) s.machine := by
  let p := (Word.execute scalarHyphenPrefix s).machine
  let q := Lower.execList ((scalarLetterPlan band).map atScalarLetter) p
  have prefixPC : p.pc = base+7480 := by
    change (Word.execute scalarHyphenPrefix s).machine.pc = _
    rw [scalar_hyphen_prefix_pc s nowrap active notWord hyphen,pc]
    bv_omega
  have letters := scalar_letter_paths band bound base p guard prefixPC
  have letterFollow : Follows scalarGet base (scalarLetterPlan band) p :=
    (follows_congr atScalarLetter scalarGet base _ _
      (fun index member => (scalar_letter_get index (scalar_letter_bounds band bound index member).1
        (scalar_letter_bounds band bound index member).2).symm)).mp letters.1
  have machine : Lower.execList scalarHyphenPrefix s.machine = p := (Word.execute_machine _ s).symm
  rw [scalarHyphenPathIndices,follows_append,follows_append,List.map_append,
    scalar_hyphen_indices_pin,scalar_letter_indices_pin band bound,Lower.execList_append,machine]
  refine ⟨⟨scalar_hyphen_follows base s pc active notWord hyphen nowrap lookActive,letterFollow⟩,?_⟩
  cases accepted : scalarLetterAccepts band
  · trivial
  · apply scalar_follow_helper _ base _ (by decide +kernel)
    apply scalar_advance_follows
    have address : BitVec.ofNat 64 (4*1886) = (7544 : Addr) := rfl
    simpa only [scalarLetterStop,accepted,↓reduceIte,Bool.false_eq_true,ite_false,address] using letters.2

#print axioms scalar_hyphen_path_follows
end SDscan.Split.InlineIdent.ScalarHelper
