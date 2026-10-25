import Validator.Showcase.LexerCore.ScanIdentPunct.RouteCode

/-!
[inferred] Scalar routing tests expose their exact Boolean results. Numeric
cursor comparisons use nonwrapping source bounds; byte tests cover all bytes.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — identifier and disjoint punctuation selectors.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem byte_eq (byte : BitVec 8) (n : Nat) (bound : n < 256) :
    byte = BitVec.ofNat 8 n ↔ byte.toNat = n := by
  rw [←BitVec.toNat_inj]
  simp [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound]

def identifierFlag (byte : BitVec 8) (vendor cursor : Nat) : Bool :=
  letterByte byte.toNat || byte.toNat == 95 || decide (vendor > cursor)

theorem identifier_test_exec (byte : BitVec 8) (vendor cursor : Nat)
    (vendorBound : vendor < 2^64) (cursorBound : cursor < 2^64) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("c@1484",.bits .w8 byte),("vendor@1684",u64 vendor),("i@1393",u64 cursor)]
      identifierPrep = .ok (env,none) ∧
      Has env [("$shortCircuitResult63",.bool (identifierFlag byte vendor cursor))] := by
  have eq95 := byte_eq byte 95 (by decide)
  by_cases h0 : 65 ≤ byte.toNat <;> by_cases h1 : byte.toNat ≤ 90 <;>
    by_cases h2 : 97 ≤ byte.toNat <;> by_cases h3 : byte.toNat ≤ 122 <;>
    by_cases h4 : byte.toNat = 95 <;> by_cases h5 : vendor > cursor
  all_goals try omega
  all_goals
    simp [identifierPrep_shape,identifierFlag,letterByte,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,
      Has,scanKeep,scanReadonly,u8,u64,Ty.accepts,Value.asBool,unsigned_eq,unsigned_ge,unsigned_le,unsigned_gt,
      BitVec.toNat_ofNat,Width.bits,Nat.mod_eq_of_lt vendorBound,Nat.mod_eq_of_lt cursorBound,
      BEq.beq,instBEqWidth.beq,eq95,h0,h1,h2,h3,h4,h5,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms identifier_test_exec
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
