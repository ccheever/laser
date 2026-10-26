import S4Shape.V2.ScanJoint.StringNormal

-- @ref LLP 0002.003#118-s4-the-route — certify each of the six accepted escape bytes in the literal string body.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape.V2.IdentProof
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def AllowedEscape (byte : Nat) : Prop := byte = 110 ∨ byte = 116 ∨ byte = 34 ∨ byte = 92 ∨ byte = 96 ∨ byte = 36

theorem escape_certificate (a : EntryInput) (m : Mem) (pos finish escape : Nat)
    (hn : a.n ≤ 16777214) (more : pos+1 < finish) (bound : finish ≤ a.n)
    (slash : byteAt a m pos = 92) (escaped : byteAt a m (pos+1) = escape) (allowed : AllowedEscape escape) :
    ∃ out, Color.exec a m (ScanSplit.Quoted.quoteEnv pos finish) body = .ok (out,.normal) ∧
      Symbolic.read out "i@1393" = .ok (u64 (pos+1+1)) ∧
      Symbolic.read out "closed@2835" = .ok (.bool false) := by
  have slashN : (m (a.source+BitVec.ofNat 64 pos)).toNat = 92 := slash
  have escapeN : (m (a.source+BitVec.ofNat 64 (pos+1))).toNat = escape := escaped
  have index : pos < a.n+64 := by omega
  have index1 : pos+1 < a.n+64 := by omega
  have notEnd : pos+1 ≠ finish := by omega
  have safe := safe_size_add pos 1 (by omega)
  have safe1 := safe_size_add (pos+1) 1 (by omega)
  have sum : BitVec.ofNat 64 pos + BitVec.ofNat 64 1 = BitVec.ofNat 64 (pos+1) := (BitVec.ofNat_add pos 1).symm
  have sum1 : BitVec.ofNat 64 (pos+1) + BitVec.ofNat 64 1 = BitVec.ofNat 64 (pos+1+1) := (BitVec.ofNat_add (pos+1) 1).symm
  rcases allowed with rfl | rfl | rfl | rfl | rfl | rfl
  all_goals
    refine ⟨_,(by change execControl _ _ _ _ _ _ = _; joint_string_body_certificate),?_,?_⟩
    all_goals simp [Symbolic.read,List.find?,Option.toExcept,ScanSplit.Quoted.quoteEnv,u64,sum,sum1]

#print axioms escape_certificate
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
