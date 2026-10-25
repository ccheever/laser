import Validator.Showcase.LexerCore.ScanIdentPunct.Candidate

/-!
[observed] Scalar choices and copies surrounding the frozen identifier endpoint.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact identifier progress assignments.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem identifier_vendor_exec (vendor cursor : Nat) (vb : vendor < 2^64) (cb : cursor < 2^64) (gt : vendor > cursor) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("vendor@1684",u64 vendor),("i@1393",u64 cursor)] identifierPair = .ok (env,none) ∧
      Has env [("$assignmentRhs72",u64 vendor)] := by
  simp [identifierPair_shape,identifierChoice_shape,identifierChoicePrep_shape,identifierVendor_shape,identifierCopy_shape,
    Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,u64,Ty.accepts,Value.asBool,unsigned_gt,
    Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt vb,Nat.mod_eq_of_lt cb,gt,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem identifier_choice_exec (vendor cursor : Nat) (vb : vendor < 2^64) (cb : cursor < 2^64) (le : vendor ≤ cursor) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("vendor@1684",u64 vendor),("i@1393",u64 cursor)] identifierChoicePrep = .ok (env,none) ∧
      Symbolic.eval env Symbolic.noLengths (.binary .gt .unsigned (.local "$lhs67") (.local "$rhs68")) = .ok (.bool false) := by
  simp [identifierChoicePrep_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,scanKeep,scanReadonly,u64,
    Ty.accepts,unsigned_gt,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt vb,Nat.mod_eq_of_lt cb,
    show ¬vendor > cursor by omega,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem identifier_args_exec (cursor finish : Nat) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("i@1393",u64 cursor),("end@1289",u64 finish)] identifierArgs = .ok (env,none) ∧
      Has env [("$callArgument69",u64 cursor),("$callArgument70",u64 finish)] := by
  simp [identifierArgs_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,u64,
    Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem identifier_result_exec (value : Nat) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("$callResult71",u64 value)] identifierResult = .ok (env,none) ∧ Has env [("$ifResult66",u64 value)] := by
  simp [identifierResult_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,u64,
    Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem identifier_copy_exec (value : Nat) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("$ifResult66",u64 value)] identifierCopy = .ok (env,none) ∧ Has env [("$assignmentRhs72",u64 value)] := by
  simp [identifierCopy_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,u64,
    Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem identifier_assign_exec (value : Nat) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals (postRO++["s@1319.depth"]) Symbolic.noLengths
      [("$assignmentRhs72",u64 value)] identifierAssign = .ok (env,none) ∧
      Has env [("i@1393",u64 value),("kind@1773",u32 1)] := by
  simp [identifierAssign_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,postRO,extra,scanReadonly,u64,u32,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
