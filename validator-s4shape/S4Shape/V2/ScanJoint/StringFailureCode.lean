import S4Shape.V2.ScanJoint.StringRefusalRow

-- @ref LLP 0002.003#118-s4-the-route — execute both V2 escape-refusal cases with exact cursor and result values.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape.V2.IdentProof
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem end_certificate (a : EntryInput) (m : Mem) (pos finish : Nat)
    (hn : a.n ≤ 16777214) (inside : pos < finish) (bound : finish ≤ a.n)
    (slash : byteAt a m pos = 92) (atEnd : pos+1 = finish) :
    ∃ out, Color.exec a m (ScanSplit.Quoted.quoteEnv pos finish) body = .ok (out,.returned [u32 4]) ∧
      Symbolic.read out "i@1393" = .ok (u64 (pos+1)) := by
  have slashN : (m (a.source+BitVec.ofNat 64 pos)).toNat = 92 := slash
  have index : pos < a.n+64 := by omega
  have safe := safe_size_add pos 1 (by omega)
  have sum : BitVec.ofNat 64 pos + BitVec.ofNat 64 1 = BitVec.ofNat 64 (pos+1) := (BitVec.ofNat_add pos 1).symm
  refine ⟨_,(by change execControl _ _ _ _ _ _ = _; joint_string_body_certificate),?_⟩
  simp [Symbolic.read,List.find?,Option.toExcept,ScanSplit.Quoted.quoteEnv,u64,sum,atEnd]

theorem invalid_certificate (a : EntryInput) (m : Mem) (pos finish : Nat)
    (hn : a.n ≤ 16777214) (more : pos+1 < finish) (bound : finish ≤ a.n)
    (slash : byteAt a m pos = 92) (invalid : ¬ AllowedEscape (byteAt a m (pos+1))) :
    ∃ out, Color.exec a m (ScanSplit.Quoted.quoteEnv pos finish) body = .ok (out,.returned [u32 4]) ∧
      Symbolic.read out "i@1393" = .ok (u64 (pos+1+1)) := by
  have slashN : (m (a.source+BitVec.ofNat 64 pos)).toNat = 92 := slash
  have n0 : (m (a.source+BitVec.ofNat 64 (pos+1))).toNat ≠ 110 := by intro h; exact invalid (Or.inl h)
  have n1 : (m (a.source+BitVec.ofNat 64 (pos+1))).toNat ≠ 116 := by intro h; exact invalid (Or.inr (Or.inl h))
  have n2 : (m (a.source+BitVec.ofNat 64 (pos+1))).toNat ≠ 34 := by intro h; exact invalid (Or.inr (Or.inr (Or.inl h)))
  have n3 : (m (a.source+BitVec.ofNat 64 (pos+1))).toNat ≠ 92 := by intro h; exact invalid (Or.inr (Or.inr (Or.inr (Or.inl h))))
  have n4 : (m (a.source+BitVec.ofNat 64 (pos+1))).toNat ≠ 96 := by intro h; exact invalid (Or.inr (Or.inr (Or.inr (Or.inr (Or.inl h)))))
  have n5 : (m (a.source+BitVec.ofNat 64 (pos+1))).toNat ≠ 36 := by intro h; exact invalid (Or.inr (Or.inr (Or.inr (Or.inr (Or.inr h)))))
  have index : pos < a.n+64 := by omega
  have index1 : pos+1 < a.n+64 := by omega
  have notEnd : pos+1 ≠ finish := by omega
  have safe := safe_size_add pos 1 (by omega)
  have safe1 := safe_size_add (pos+1) 1 (by omega)
  have sum : BitVec.ofNat 64 pos + BitVec.ofNat 64 1 = BitVec.ofNat 64 (pos+1) := (BitVec.ofNat_add pos 1).symm
  have sum1 : BitVec.ofNat 64 (pos+1) + BitVec.ofNat 64 1 = BitVec.ofNat 64 (pos+1+1) := (BitVec.ofNat_add (pos+1) 1).symm
  refine ⟨_,(by change execControl _ _ _ _ _ _ = _; joint_string_body_certificate),?_⟩
  simp [Symbolic.read,List.find?,Option.toExcept,ScanSplit.Quoted.quoteEnv,u64,sum,sum1]

#print axioms end_certificate
#print axioms invalid_certificate
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
