import Validator.Showcase.LexerCore.ScanDecimal.Fraction

/-!
[inferred] Digit bytes bypass vendor/identifier calls by the real frozen tests.
The three finite certificates initialize only the routing temporaries they use.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — select the decimal arm without a helper oracle.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem unsigned_gt (w : Width) (x y : BitVec w.bits) :
    evalBinary .gt .unsigned (.bits w x) (.bits w y) = .ok (.bool (x.toNat > y.toNat)) := by
  simp [evalBinary,integer,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,instBEqSignedness.beq,
    Signedness.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure]
attribute [local simp] unsigned_gt

 theorem vendor_certificate (a : EntryInput) (m : Mem) (cursor byte : Nat)
    (hc : cursor ≤ 16777214) (digit : digitByte byte = true) :
    ∃ e, numberExec a m [("c@1484",u8 byte),("i@1393",u64 cursor)] ScanSplit.vendorSetup = .ok (e,.normal) ∧
      Symbolic.read e "vendor@1684" = .ok (u64 cursor) ∧
      Symbolic.read e "c@1484" = .ok (u8 byte) ∧ Symbolic.read e "i@1393" = .ok (u64 cursor) := by
  have bounds : 48 ≤ byte ∧ byte ≤ 57 := by simpa [digitByte] using digit
  have byte8 : byte < 2^8 := by omega
  have notDash : byte ≠ 45 := by omega
  refine ⟨_,(by change execControl _ _ _ _ _ _ = _; number_cert),?_,?_,?_⟩
  all_goals simp [Symbolic.read,List.find?,Option.toExcept,u64,u8]

 theorem identifier_prep_certificate (a : EntryInput) (m : Mem) (cursor byte : Nat)
    (hc : cursor ≤ 16777214) (digit : digitByte byte = true) :
    ∃ e, numberExec a m [("c@1484",u8 byte),("i@1393",u64 cursor),("vendor@1684",u64 cursor)]
        (setup ScanSplit.route) = .ok (e,.normal) ∧
      Symbolic.read e "$shortCircuitResult63" = .ok (.bool false) ∧
      Symbolic.read e "c@1484" = .ok (u8 byte) ∧
      Symbolic.read e "i@1393" = .ok (u64 cursor) := by
  have bounds : 48 ≤ byte ∧ byte ≤ 57 := by simpa [digitByte] using digit
  have byte8 : byte < 2^8 := by omega
  have notUpper : ¬65 ≤ byte := by omega
  have notLower : ¬97 ≤ byte := by omega
  have notUnderscore : byte ≠ 95 := by omega
  refine ⟨_,(by change execControl _ _ _ _ _ _ = _; number_cert),?_,?_,?_⟩
  all_goals simp [Symbolic.read,List.find?,Option.toExcept,u64,u8]

 theorem digit_prep_certificate (a : EntryInput) (m : Mem) (cursor byte : Nat)
    (digit : digitByte byte = true) :
    ∃ e, numberExec a m [("c@1484",u8 byte),("i@1393",u64 cursor)] (setup LaserFragment.stmt_934_0) = .ok (e,.normal) ∧
      Symbolic.read e "$shortCircuitResult78" = .ok (.bool true) ∧
      Symbolic.read e "i@1393" = .ok (u64 cursor) := by
  have bounds : 48 ≤ byte ∧ byte ≤ 57 := by simpa [digitByte] using digit
  have byte8 : byte < 2^8 := by omega
  have low : 48 ≤ byte := bounds.1
  have high : byte ≤ 57 := bounds.2
  refine ⟨_,(by change execControl _ _ _ _ _ _ = _; number_cert),?_,?_⟩
  all_goals simp [Symbolic.read,List.find?,Option.toExcept,u64,u8]

def otherwise : Stmt → Stmt | .ite _ _ _ x => x | _ => .skip

theorem route_shape : ScanSplit.route =
    .ite (setup ScanSplit.route) (test ScanSplit.route) (yes ScanSplit.route) LaserFragment.stmt_934_0 := rfl

theorem numeric_shape : LaserFragment.stmt_934_0 =
    .ite (setup LaserFragment.stmt_934_0) (test LaserFragment.stmt_934_0) arm (otherwise LaserFragment.stmt_934_0) := rfl

theorem route_test : test ScanSplit.route = .local "$shortCircuitResult63" := rfl
theorem numeric_test : test LaserFragment.stmt_934_0 = .local "$shortCircuitResult78" := rfl

end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
