import Validator.Showcase.LexerCore.ScanIdentPunct.PunctCode
import Validator.Showcase.LexerCore.ScanIdentPunct.Candidate
import Validator.Showcase.LexerCore.Rules.PureCertificates

/-!
[observed] Punctuation argument, lookahead and result-copy certificates.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — actual scalar punctuation setup.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def lookInput (cursor finish : Nat) : Env := [("i@1393",u64 cursor),("end@1289",u64 finish)]
def lookPairEnv (cursor finish : Nat) : Env := ("$rhs369",u64 1)::("$lhs368",u64 cursor)::lookInput cursor finish
def lookEnv (cursor finish : Nat) : Env := ("$rhs371",u64 finish)::("$lhs370",u64 (cursor+1))::lookPairEnv cursor finish

theorem look_prep_exec (cursor finish : Nat) (cursorBound : cursor+1 ≤ 16777215) (finishBound : finish ≤ 16777214) :
    Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths (lookInput cursor finish) lookPrep = .ok (lookEnv cursor finish,none) ∧
      Symbolic.eval (lookEnv cursor finish) Symbolic.noLengths (.binary .lt .unsigned (.local "$lhs370") (.local "$rhs371")) =
        .ok (.bool (decide (cursor+1 < finish))) := by
  have pair : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths (lookInput cursor finish)
      (.seq (.assign "$lhs368" (.local "i@1393")) (.assign "$rhs369" (.lit (u64 1)))) = .ok (lookPairEnv cursor finish,none) := by
    simp [Symbolic.exec,Symbolic.eval,Symbolic.read_cons,lookInput,lookPairEnv,scanKeep,scanReadonly,u64,
      Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have guard : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths (lookPairEnv cursor finish)
      (.guard (.safe .add .unsigned (.local "$lhs368") (.local "$rhs369") 0 9007199254740991)
        ⟨"lexer.lsr",158,26,[]⟩ "E_OVERFLOW") = .ok (lookPairEnv cursor finish,none) := by
    apply Symbolic.pure_guard
    simpa [Symbolic.eval,Symbolic.read_cons,lookPairEnv,u64,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure] using
      congrArg (fun x => x.map Value.bool) (safe_size_add cursor 1 (by omega))
  have tail : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths (lookPairEnv cursor finish)
      (.seq (.assign "$lhs370" (.binary .add .unsigned (.local "$lhs368") (.local "$rhs369")))
        (.assign "$rhs371" (.local "end@1289"))) = .ok (lookEnv cursor finish,none) := by
    simp [Symbolic.exec,Symbolic.eval,Symbolic.read_cons,lookPairEnv,lookEnv,lookInput,scanKeep,scanReadonly,u64,
      unsigned_add,Width.bits,←BitVec.ofNat_add,Ty.accepts,BEq.beq,instBEqWidth.beq,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  constructor
  · rw [lookPrep_shape]
    exact Symbolic.pure_seq pair (Symbolic.pure_seq guard tail)
  · simp [Symbolic.eval,Symbolic.read_cons,lookEnv,u64,unsigned_lt,Width.bits,BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt (show cursor+1 < 2^64 by omega),Nat.mod_eq_of_lt (show finish < 2^64 by omega),
      Bind.bind,Except.bind,Pure.pure,Except.pure]

def lookArithmeticEnv (cursor : Nat) : Env :=
  [("$rhs373",u64 1),("$lhs372",u64 cursor),("i@1393",u64 cursor)]

theorem look_arithmetic_exec (cursor : Nat) (bound : cursor+1 ≤ 16777215) :
    Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("i@1393",u64 cursor)] lookArithmetic =
      .ok (lookArithmeticEnv cursor,none) := by
  have guard : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths (lookArithmeticEnv cursor)
      (.guard (.safe .add .unsigned (.local "$lhs372") (.local "$rhs373") 0 9007199254740991)
        ⟨"lexer.lsr",159,11,[]⟩ "E_OVERFLOW") = .ok (lookArithmeticEnv cursor,none) := by
    apply Symbolic.pure_guard
    simpa [Symbolic.eval,Symbolic.read_cons,lookArithmeticEnv,u64,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure] using
      congrArg (fun x => x.map Value.bool) (safe_size_add cursor 1 (by omega))
  have shape : lookArithmetic =
      .seq (.assign "$lhs372" (.local "i@1393"))
        (.seq (.assign "$rhs373" (.lit (u64 1)))
          (.guard (.safe .add .unsigned (.local "$lhs372") (.local "$rhs373") 0 9007199254740991)
            ⟨"lexer.lsr",159,11,[]⟩ "E_OVERFLOW")) := rfl
  rw [shape]
  have first : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("i@1393",u64 cursor)]
      (.assign "$lhs372" (.local "i@1393")) =
      .ok ([("$lhs372",u64 cursor),("i@1393",u64 cursor)],none) :=
    Symbolic.pure_assign rfl decl_99 (by simp [scanKeep,scanReadonly]) rfl
  have second : Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("$lhs372",u64 cursor),("i@1393",u64 cursor)] (.assign "$rhs373" (.lit (u64 1))) =
      .ok (lookArithmeticEnv cursor,none) :=
    Symbolic.pure_assign rfl decl_100 (by simp [scanKeep,scanReadonly]) rfl
  exact Symbolic.pure_seq first (Symbolic.pure_seq second guard)

theorem look_index_exec (cursor : Nat) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("$lhs372",u64 cursor),("$rhs373",u64 1)] lookIndex = .ok (env,none) ∧ Has env [("$index374",u64 (cursor+1))] := by
  simp [lookIndex_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,u64,
    unsigned_add,Width.bits,←BitVec.ofNat_add,Ty.accepts,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem look_no_exec :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [] lookNo = .ok (env,none) ∧ Has env [("$ifResult367",u8 0)] := by
  simp [lookNo_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,u8,
    Width.bits,Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem look_copy_exec (byte : BitVec 8) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("$loadField375",.bits .w8 byte)] lookCopy =
      .ok (env,none) ∧ Has env [("$ifResult367",.bits .w8 byte)] := by
  simp [lookCopy_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,
    Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem punct_left_exec (byte : BitVec 8) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("c@1484",.bits .w8 byte)] punctLeft =
      .ok (env,none) ∧ Has env [("$callArgument366",.bits .w8 byte)] := by
  simp [punctLeft_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,
    Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem punct_right_exec (byte : BitVec 8) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("$ifResult367",.bits .w8 byte)] punctRight =
      .ok (env,none) ∧ Has env [("$callArgument376",.bits .w8 byte)] := by
  simp [punctRight_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,
    Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
