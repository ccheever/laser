import S4Shape.V2.ScanJoint.StringLoop

-- @ref LLP 0002.003#118-s4-the-route — literal normal string-body certificates reuse the frozen ten-case partition.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape.V2.IdentProof
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

macro "joint_string_body_certificate" : tactic => `(tactic| (
  repeat' first
  | control_step
  | solve | simp (disch := omega) [*,Color.keep,ScanSplit.Quoted.quoteKeep,Scan.scanReadonly,
      ScanSplit.Quoted.quoteEnv,Scan.sourceLengths,controlReadAtom,
      Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,Option.toExcept,Ty.accepts,Value.asBool,Value.asNat,
      show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,
      Width.bits,integer,u64,u8,byteFetch,byteAt,unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,
      bits_beq,BitVec.toNat_ofNat,BitVec.toNat_eq,BitVec.ofNat_toNat,BitVec.setWidth_eq,Nat.mod_eq_of_lt,Nat.reduceMod,
      Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq] <;>
      (first | rfl | omega | constructor <;> rfl)
  | solve | rfl))

theorem plain_certificate (a : EntryInput) (m : Mem) (pos finish : Nat)
    (hn : a.n ≤ 16777214) (inside : pos < finish) (bound : finish ≤ a.n)
    (notQuote : byteAt a m pos ≠ 34) (notSlash : byteAt a m pos ≠ 92) :
    ∃ out, Color.exec a m (ScanSplit.Quoted.quoteEnv pos finish) body = .ok (out,.normal) ∧
      Symbolic.read out "i@1393" = .ok (u64 (pos+1)) ∧
      Symbolic.read out "closed@2835" = .ok (.bool false) := by
  have notQuoteN : (m (a.source+BitVec.ofNat 64 pos)).toNat ≠ 34 := notQuote
  have notSlashN : (m (a.source+BitVec.ofNat 64 pos)).toNat ≠ 92 := notSlash
  have index : pos < a.n+64 := by omega
  have safe := safe_size_add pos 1 (by omega)
  have sum : BitVec.ofNat 64 pos + BitVec.ofNat 64 1 = BitVec.ofNat 64 (pos+1) := (BitVec.ofNat_add pos 1).symm
  refine ⟨_,(by change execControl _ _ _ _ _ _ = _; joint_string_body_certificate),?_,?_⟩
  all_goals simp [Symbolic.read,List.find?,Option.toExcept,ScanSplit.Quoted.quoteEnv,u64,sum]

#print axioms plain_certificate
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
