import S4Shape.V2.ScanJoint.StringEscape

-- @ref LLP 0002.003#118-s4-the-route — the literal closing quote takes the actual break with the same cursor and closed flag.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape.V2.IdentProof
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem close_certificate (a : EntryInput) (m : Mem) (pos finish : Nat)
    (hn : a.n ≤ 16777214) (inside : pos < finish) (bound : finish ≤ a.n)
    (quote : byteAt a m pos = 34) :
    ∃ out, Color.exec a m (ScanSplit.Quoted.quoteEnv pos finish) body = .ok (out,.breakLoop) ∧
      Symbolic.read out "i@1393" = .ok (u64 (pos+1)) ∧
      Symbolic.read out "closed@2835" = .ok (.bool true) := by
  have quoteN : (m (a.source+BitVec.ofNat 64 pos)).toNat = 34 := quote
  have index : pos < a.n+64 := by omega
  have safe := safe_size_add pos 1 (by omega)
  have sum : BitVec.ofNat 64 pos + BitVec.ofNat 64 1 = BitVec.ofNat 64 (pos+1) := (BitVec.ofNat_add pos 1).symm
  refine ⟨_,(by change execControl _ _ _ _ _ _ = _; joint_string_body_certificate),?_,?_⟩
  all_goals simp [Symbolic.read,List.find?,Option.toExcept,ScanSplit.Quoted.quoteEnv,u64,sum]

#print axioms close_certificate
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
