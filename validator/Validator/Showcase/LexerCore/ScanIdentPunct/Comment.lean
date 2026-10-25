import Validator.Showcase.LexerCore.ScanIdentPunct.White

/-!
[inferred] Exclude the actual comment break, retaining the loaded byte for
subsequent token classification. The slash arm uses the proved at summary.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked noncomment continuation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def commentEnv (byte : BitVec 8) : Env :=
  [("$shortCircuitResult18",.bool false),("$shortCircuitLeft17",.bool false),
   ("$equalityRight16",u8 47),("$equalityLeft15",.bits .w8 byte),("c@1484",.bits .w8 byte)]

theorem nonslash_exec (byte : BitVec 8) (nonslash : byte ≠ 47) :
    Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("c@1484",.bits .w8 byte)]
      Comment.branch = .ok (commentEnv byte,none) := by
  have nb47 : byte ≠ (47#8) := nonslash
  rw [Comment.branch_shape,Comment.preparation_shape,Comment.lookahead_shape,pair_shape,left_shape,result_shape]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read_cons,scanKeep,scanReadonly,commentEnv,
    u8,Ty.accepts,Value.asBool,unsigned_eq,BEq.beq,instBEqWidth.beq,nb47,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem local_bool (input : Inputs c [(name,.bool flag)]) :
    evalBool c.frame c.state (.local name) = .ok flag := by
  have h := input (name,.bool flag) (by simp)
  simp [evalBool,eval,h,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

-- Small prefix certificates for the selected slash arm.
def slashPrelude : Stmt := .seq Comment.testPair (.seq Comment.storeLeft Comment.storeResult)
def slashEnv : Env := [("$shortCircuitResult18",.bool true),("$shortCircuitLeft17",.bool true),
  ("$equalityRight16",u8 47),("$equalityLeft15",u8 47),("c@1484",u8 47)]

theorem slash_prelude_exec :
    Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("c@1484",u8 47)]
      slashPrelude = .ok (slashEnv,none) := by
  simp [slashPrelude,pair_shape,left_shape,result_shape,Symbolic.exec,Symbolic.eval,
    Symbolic.read_cons,scanKeep,scanReadonly,slashEnv,u8,Ty.accepts,Value.asBool,unsigned_eq,
    BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
