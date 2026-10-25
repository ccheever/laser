import Validator.Showcase.LexerLeaf.Simple.ThresholdPool

/-!+[inferred] The threshold helper returns ASCII digits at every u64 index.
The frozen numeric-pool fact is checked before the addition, including default 0.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — threshold helper semantics.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

private theorem threshold_exec (base : Addr) (mem : Mem) (i : BitVec 64)
    (hmem : ∀ j, j < 309 → mem (base+BitVec.ofNat 64 j) = poolDigit j) :
    ∃ env', execWith
      (readAtom LaserFragment.fn_937.locals ["i@265"] noLengths (byteFetch "$threshold" base 309 mem))
      LaserFragment.fn_937.locals ["i@265"] noLengths [("i@265",.bits .w64 i)]
      LaserFragment.fn_937.body = .ok (env',some [u8 (thresholdValue i.toNat)]) := by
  by_cases hi : i.toNat < 309
  · have hi' : (i.toNat : Int) < 309 := by omega
    have hd := poolDigit_bound i.toNat
    have hd0 : (0 : Int) ≤ ((poolDigit i.toNat).toNat : Int) := by omega
    have hd9 : ((poolDigit i.toNat).toNat : Int) ≤ 9 := by omega
    have ascii : poolDigit i.toNat + (48 : BitVec 8) =
        BitVec.ofNat 8 (48+(poolDigit i.toNat).toNat) := by
      rw [BitVec.add_def]
      simp [Nat.add_comm]
    have hmemory : mem (base+i) = poolDigit i.toNat := by
      simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using hmem i.toNat hi
    simp [hi,hi',hd0,hd9,hmemory,ascii,thresholdValue_digit,
      LaserFragment.fn_937,execWith,readAtom,Symbolic.eval,Symbolic.evalList,Symbolic.read,
      evalBinary,Value.asBool,Value.asNat,Value.asInt,Option.toExcept,Bind.bind,Except.bind,
      Pure.pure,Except.pure,BinOp.ctorIdx,Signedness.ctorIdx,Width.ctorIdx,Width.bits,
      BEq.beq,Ty.accepts,u8,byteFetch,integer,instBEqWidth.beq,instBEqBinOp.beq,
      instBEqSignedness.beq]
    exact congrArg (Value.bits .w8) ascii
  · have hi' : ¬ (i.toNat : Int) < 309 := by omega
    have hd := poolDigit_default i.toNat (by omega)
    simp [hi,hi',hd,thresholdValue_digit,LaserFragment.fn_937,execWith,readAtom,
      Symbolic.eval,Symbolic.evalList,Symbolic.read,evalBinary,Value.asBool,Value.asNat,
      Value.asInt,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BinOp.ctorIdx,
      Signedness.ctorIdx,Width.ctorIdx,Width.bits,BEq.beq,Ty.accepts,u8,byteFetch,integer,
      instBEqWidth.beq,instBEqBinOp.beq,instBEqSignedness.beq]

theorem threshold_digit (a : EntryInput) : threshold_digit_contract a := by
  intro before i fn hfn
  have lookup : lexerS3.function "threshold_digit" = .ok LaserFragment.fn_937 := rfl
  rw [lookup] at hfn
  cases hfn
  apply Checked.triple
  intro c hc
  rcases hc with ⟨_,⟨rfl,ready⟩,pool,inputs⟩
  obtain ⟨base,hbuffer,hregion,hwrap,hinit,hmem⟩ := threshold_context pool
  have reads := byteFetch_sound lexerS3 a c.frame c.state.mem c.state.initialized "$threshold"
    (Region.mk "$threshold" .constant base 309 1 false) hbuffer rfl hregion hwrap hinit
  obtain ⟨env',hexec⟩ := threshold_exec base c.state.mem i hmem
  obtain ⟨t,hpath,hframe,heffect,ha⟩ := execRead_sound lexerS3 a LaserFragment.fn_937.body c
    ready.2.2.1 ready.2.2.2.1 (agrees_of_inputs inputs)
    (noLengths_sound c.frame c.state) reads hexec
  refine ⟨.returned,[u8 (thresholdValue i.toNat)],t,hpath,rfl,?_,?_,
    effect_of_read ready hframe (segment_callers hpath.segment) heffect⟩
  · rw [thresholdValue_digit]; omega
  · rw [thresholdValue_digit]
    have bound := poolDigit_bound i.toNat
    omega

#print axioms threshold_digit
end Validator.Showcase.FragmentV1.Lexer.Simple
