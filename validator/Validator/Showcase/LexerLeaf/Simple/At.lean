import Validator.Showcase.LexerLeaf.Simple.MemoryCommon

/-!+[inferred] Total lookahead, including the padding window and out-of-range zero.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — padded source descriptor.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

def sourceLengths (a : EntryInput) (n : Name) : EvalM Value :=
  if n = "b" then .ok (u64 (a.n+64)) else .error "not the source descriptor"

theorem source_length_bound (h : Source a c) : a.n+64 < 2^64 := by
  have hn : a.n ≤ 16777214 := h.1.1.1
  omega

theorem source_lengths (h : Source a c) (n : Name) :
    Sound (sourceLengths a n) (FragmentV1.eval c.frame c.state (.len n)) := by
  intro v hv
  unfold sourceLengths at hv
  split at hv
  next he =>
    subst n
    cases hv
    simp [FragmentV1.eval,h.2,source_length_bound h,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
  next he => contradiction

theorem «at» (a : EntryInput) : at_contract a := by
  intro before i
  apply read_summary a LaserFragment.fn_944 before (Source a)
    [("i@698", .bits .w64 i)]
    [u8 (if i.toNat < a.n+64 then byteAt a before.state.mem i.toNat else 0)]
    (sourceLengths a) (byteFetch "b" a.source (a.n+64) before.state.mem)
  · rfl
  · exact source_lengths
  · exact source_fetch
  · intro source
    have hlen := source_length_bound source
    by_cases hi : i.toNat < a.n+64
    · have hi' : (i.toNat : Int) < (a.n : Int)+64 := by omega
      simp [hi,hi',LaserFragment.fn_944,BitVec.toNat_eq,execWith,readAtom,Symbolic.eval,
        Symbolic.evalList,Symbolic.read,paramNames,evalBinary,Value.asBool,Value.asNat,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BinOp.ctorIdx,
        Signedness.ctorIdx,Width.ctorIdx,Width.bits,BEq.beq,Ty.accepts,u8,u64,byteAt,byteFetch,sourceLengths,
        integer,instBEqWidth.beq,instBEqBinOp.beq,instBEqSignedness.beq,
        Nat.mod_eq_of_lt hlen,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    · have hi' : ¬ (i.toNat : Int) < (a.n : Int)+64 := by omega
      simp [hi,hi',LaserFragment.fn_944,BitVec.toNat_eq,execWith,readAtom,Symbolic.eval,
        Symbolic.evalList,Symbolic.read,paramNames,evalBinary,Value.asBool,Value.asNat,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BinOp.ctorIdx,
        Signedness.ctorIdx,Width.ctorIdx,Width.bits,BEq.beq,Ty.accepts,u8,u64,byteAt,byteFetch,sourceLengths,
        integer,instBEqWidth.beq,instBEqBinOp.beq,instBEqSignedness.beq,
        Nat.mod_eq_of_lt hlen,BitVec.ofNat_toNat,BitVec.setWidth_eq]

#print axioms «at»
end Validator.Showcase.FragmentV1.Lexer.Simple
