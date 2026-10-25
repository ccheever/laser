import Validator.Showcase.LexerCore.ScanIdentPunct.Scalar

/-!
[inferred] The actual inlined whitespace test takes its false branch for the
byte selected by BodyReady, without executing its increment or continue.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — nonspace route certificate.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 200000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def whiteEnv (byte : BitVec 8) : Env :=
  [("$shortCircuitResult10",.bool false),("$equalityRight12",u8 9),("$equalityLeft11",.bits .w8 byte),
   ("$shortCircuitResult10",.bool false),("$shortCircuitLeft9",.bool false),("$equalityRight8",u8 32),
   ("$equalityLeft7",.bits .w8 byte),("$eagerPredicateArgument6",.bits .w8 byte),("c@1484",.bits .w8 byte)]

theorem white_exec (byte : BitVec 8) (nonspace : spaceByte byte.toNat = false) :
    Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("c@1484",.bits .w8 byte)]
      whitespaceBranchCode = .ok (whiteEnv byte,none) := by
  have n32 : byte ≠ 32 := by intro eq; subst byte; simp [spaceByte] at nonspace
  have n9 : byte ≠ 9 := by intro eq; subst byte; simp [spaceByte] at nonspace
  rw [space_branch_code]
  have nb32 : byte ≠ (32#8) := n32
  have nb9 : byte ≠ (9#8) := n9
  simp [spacePrepCode,whitespaceBranchCode,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,
    scanKeep,scanReadonly,whiteEnv,u8,Ty.accepts,Value.asBool,unsigned_eq,BEq.beq,instBEqWidth.beq,
    nb32,nb9,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms white_exec
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
