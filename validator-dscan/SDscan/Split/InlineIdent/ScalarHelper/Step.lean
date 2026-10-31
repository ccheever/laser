import SDscan.Split.InlineIdent.ScalarHelper.StepData

/-! [inferred] The actual scalar loop implements one identifier-predicate decision.
-- @ref LLP 0002.003#34-producers — ordinary words, hyphen-letter lookahead and stopping paths use their checked PCs.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarNextByte (s : FragmentV1Machine.State) : Byte :=
  s.machine.mem (s.machine.mem.readLE (s.machine.x 6+0x20e8) 8+(s.machine.x 11+1))

structure ScalarStep (base : Addr) (s : FragmentV1Machine.State) (advance : Bool) where
  indices : List Nat
  checked : scalarScanPathCheck indices = true
  follows : Follows scalarGet base indices s.machine
  cursor : (Word.execute (indices.map scalarGet) s).machine.x 11 =
    if advance then s.machine.x 11+1 else s.machine.x 11
  pc : (Word.execute (indices.map scalarGet) s).machine.pc =
    if advance then base+7328 else base+7556
  gp : ∀ r : Fin 31, r.val ∉ scalarClobbers →
    (Word.execute (indices.map scalarGet) s).machine.x r = s.machine.x r

theorem scalar_iteration_word (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7328) (active : s.machine.x 11 < s.machine.x 10)
    (word : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = true) :
    Nonempty (ScalarStep base s true) := by
  refine ⟨⟨scalarWordIndices,scalar_word_path_checked,
    scalar_follow_helper _ base s.machine (by decide +kernel) (scalar_word_follows base s pc active word),?_,?_,
    scalar_word_gp s⟩⟩
  · rw [scalar_word_source_pin,scalar_word_path_cursor]
    rfl
  · rw [scalar_word_source_pin,scalar_word_path_pc s active word,pc]
    rfl

theorem scalar_ordinary_stop_step (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7328) (active : s.machine.x 11 < s.machine.x 10)
    (notWord : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = false)
    (notHyphen : (scalarCurrent s).setWidth 64 ≠ 45) :
    Nonempty (ScalarStep base s false) := by
  refine ⟨⟨scalarOrdinaryStopIndices,scalar_stop_path_checked,
    scalar_follow_helper _ base s.machine (by decide +kernel) (scalar_ordinary_stop_follows base s pc active notWord notHyphen),?_,?_,
    scalar_stop_path_gp s⟩⟩
  · rw [scalar_stop_source_pin,scalar_ordinary_stop_cursor]
    rfl
  · rw [scalar_stop_source_pin,scalar_ordinary_stop_pc s active notWord notHyphen,pc]
    change base+7328+228 = base+7556
    bv_omega

theorem scalar_hyphen_step (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7328) (active : s.machine.x 11 < s.machine.x 10)
    (notWord : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = false)
    (hyphen : (scalarCurrent s).setWidth 64 = 45)
    (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64)
    (lookActive : s.machine.x 11+1 < s.machine.mem.readLE (s.machine.x 6+0x20f0) 8)
    (outside : OutsidePrivate (s.machine.x 6)
      (s.machine.mem.readLE (s.machine.x 6+0x20e8) 8+(s.machine.x 11+1))) :
    Nonempty (ScalarStep base s (Showcase.Spec.letter (scalarNextByte s))) := by
  let band := scalarLetterChoose ((scalarNextByte s).setWidth 64)
  have bandBound : band < 5 := scalar_letter_choose_bound _
  have accepted : scalarLetterAccepts band = Showcase.Spec.letter (scalarNextByte s) := scalar_letter_choose_byte _
  have byte : (Word.execute scalarHyphenPrefix s).machine.x 13 = (scalarNextByte s).setWidth 64 :=
    scalar_hyphen_prefix_byte s nowrap outside
  have guard : ScalarLetterGuard ((Word.execute scalarHyphenPrefix s).machine.x 13) band := by
    rw [byte]
    exact scalar_letter_choose_guard _
  refine ⟨⟨scalarHyphenPathIndices band,scalar_hyphen_path_checked ⟨band,bandBound⟩,
    scalar_hyphen_path_follows base s band bandBound pc active notWord hyphen nowrap lookActive guard,?_,?_,?_⟩⟩
  · rw [scalar_hyphen_path_cursor s band bandBound nowrap,accepted]
  · rw [scalar_hyphen_path_pc base s band bandBound pc active notWord hyphen nowrap guard,accepted]
  · exact scalar_hyphen_path_gp s band bandBound nowrap

theorem scalar_step (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7328) (active : s.machine.x 11 < s.machine.x 10)
    (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64)
    (lookActive : s.machine.x 11+1 < s.machine.mem.readLE (s.machine.x 6+0x20f0) 8)
    (outside : OutsidePrivate (s.machine.x 6)
      (s.machine.mem.readLE (s.machine.x 6+0x20e8) 8+(s.machine.x 11+1))) :
    Nonempty (ScalarStep base s (Showcase.Spec.continues (scalarCurrent s) (scalarNextByte s))) := by
  rw [scalar_continues]
  cases word : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) with
  | true => simpa only [Bool.true_or] using scalar_iteration_word base s pc active word
  | false =>
    by_cases hyphen : (scalarCurrent s).setWidth 64 = 45
    · have byteEq : (scalarCurrent s == 45) = true := by
        rw [scalar_hyphen_encoding]
        exact beq_iff_eq.mpr hyphen
      simpa only [Bool.false_or,byteEq,Bool.true_and] using
        scalar_hyphen_step base s pc active word hyphen nowrap lookActive outside
    · have byteEq : (scalarCurrent s == 45) = false := by
        rw [scalar_hyphen_encoding]
        exact beq_eq_false_iff_ne.mpr hyphen
      simpa only [Bool.false_or,byteEq,Bool.false_and] using scalar_ordinary_stop_step base s pc active word hyphen

#print axioms scalar_step
end SDscan.Split.InlineIdent.ScalarHelper
