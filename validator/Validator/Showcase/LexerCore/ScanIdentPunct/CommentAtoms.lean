import Validator.Showcase.LexerCore.ScanIdentPunct.Comment
import Validator.Showcase.LexerCore.ScanIdentPunct.Branch
import Validator.Showcase.LexerCore.Rules.PureCertificates

/-!
[inferred] Checked arithmetic and result copies for the slash lookahead arm.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — discharge the real comment-call arguments.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def commentArgsEnv (cursor : Nat) : Env :=
  [("$callArgument21",u64 (cursor+1)),("$rhs20",u64 1),("$lhs19",u64 cursor),("i@1393",u64 cursor)]

theorem comment_args_exec (cursor : Nat) (bound : cursor+1 ≤ 9007199254740991) :
    Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("i@1393",u64 cursor)]
      Comment.arguments = .ok (commentArgsEnv cursor,none) := by
  let e0 : Env := [("i@1393",u64 cursor)]
  let e1 : Env := ("$lhs19",u64 cursor)::e0
  let e2 : Env := ("$rhs20",u64 1)::e1
  have first : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths e0
      (.assign "$lhs19" (.local "i@1393")) = .ok (e1,none) :=
    Symbolic.pure_assign rfl decl_22 (by simp [scanKeep,scanReadonly]) rfl
  have second : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths e1
      (.assign "$rhs20" (.lit (u64 1))) = .ok (e2,none) :=
    Symbolic.pure_assign rfl decl_23 (by simp [scanKeep,scanReadonly]) rfl
  have guard : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths e2
      (.guard (.safe .add .unsigned (.local "$lhs19") (.local "$rhs20") 0 9007199254740991)
        ⟨"lexer.lsr",68,25,[]⟩ "E_OVERFLOW") = .ok (e2,none) := by
    apply Symbolic.pure_guard
    simpa [Symbolic.eval,Symbolic.read_cons,e2,e1,e0,u64,Except.map,
      Bind.bind,Except.bind,Pure.pure,Except.pure] using
      congrArg (fun x => x.map Value.bool) (safe_size_add cursor 1 bound)
  have last : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths e2
      (.assign "$callArgument21" (.binary .add .unsigned (.local "$lhs19") (.local "$rhs20"))) =
      .ok (commentArgsEnv cursor,none) := by
    apply Symbolic.pure_assign (value := u64 (cursor+1))
    · simp [Symbolic.eval,Symbolic.read_cons,e2,e1,e0,u64,unsigned_add,Width.bits,←BitVec.ofNat_add,
        Bind.bind,Except.bind,Pure.pure,Except.pure]
    · exact decl_24
    · simp [scanKeep,scanReadonly]
    · rfl
  rw [Comment.arguments_shape]
  exact Symbolic.pure_seq (Symbolic.pure_seq first second) (Symbolic.pure_seq guard last)

theorem comment_copy_exec (byte : BitVec 8) :
    Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("$callResult22",.bits .w8 byte)]
      Comment.copyResult = .ok ([("$equalityLeft23",.bits .w8 byte),("$callResult22",.bits .w8 byte)],none) := by
  rw [Comment.copy_shape]
  exact Symbolic.pure_assign rfl decl_26 (by simp [scanKeep,scanReadonly]) rfl

theorem comment_compare_exec (byte : BitVec 8) (ne : byte ≠ (47#8)) :
    Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("$equalityLeft23",.bits .w8 byte)]
      Comment.comparison = .ok ([("$shortCircuitResult18",.bool false),("$equalityRight24",u8 47),
        ("$equalityLeft23",.bits .w8 byte)],none) := by
  rw [Comment.comparison_shape]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read_cons,scanKeep,scanReadonly,u8,Ty.accepts,Value.asBool,
    unsigned_eq,BEq.beq,instBEqWidth.beq,ne,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem slash_spine : Spine slashPrelude Comment.lookahead Comment.preparation := by
  rw [Comment.preparation_shape]
  exact .seq _ (.seq _ (.last _ _))

#print axioms comment_args_exec
#print axioms comment_copy_exec
#print axioms comment_compare_exec
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
