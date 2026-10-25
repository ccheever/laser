import Validator.Showcase.LexerCore.ScanIdentPunct.Route

/-!
[observed] Scalar pieces of the frozen vendor choice and its result setup.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact vendor-call routing assignments.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem vendor_nondash_exec (byte : BitVec 8) (cursor : Nat) (ne : byte ≠ (45#8)) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("c@1484",.bits .w8 byte),("i@1393",u64 cursor)] vendorCode = .ok (env,none) ∧
      Has env [("vendor@1684",u64 cursor),("kind@1773",u32 0)] := by
  simp [vendorCode_shape,vendorPair_shape,vendorChoice_shape,vendorPrep_shape,vendorNo_shape,
    vendorCopy_shape,vendorAssign_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,
    scanKeep,scanReadonly,u64,u32,u8,Width.bits,Ty.accepts,Value.asBool,unsigned_eq,BEq.beq,instBEqWidth.beq,ne,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem vendor_prep_exec :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("c@1484",u8 45)] vendorPrep = .ok (env,none) ∧
      Symbolic.eval env Symbolic.noLengths
        (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft36") (.local "$equalityRight37"))) =
        .ok (.bool true) := by
  simp [vendorPrep_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,scanKeep,scanReadonly,u8,
    Width.bits,Ty.accepts,Value.asBool,unsigned_eq,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem vendor_args_exec (cursor finish : Nat) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("i@1393",u64 cursor),("end@1289",u64 finish)] vendorArgs = .ok (env,none) ∧
      Has env [("$callArgument38",u64 cursor),("$callArgument39",u64 finish)] := by
  simp [vendorArgs_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,u64,
    Width.bits,Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem vendor_result_exec (value : Nat) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("$callResult40",u64 value)] vendorResult = .ok (env,none) ∧ Has env [("$ifResult35",u64 value)] := by
  simp [vendorResult_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,u64,
    Width.bits,Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem vendor_copy_exec (value : Nat) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("$ifResult35",u64 value)] vendorCopy = .ok (env,none) ∧ Has env [("$initializer41",u64 value)] := by
  simp [vendorCopy_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,u64,
    Width.bits,Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem vendor_assign_exec (value : Nat) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("$initializer41",u64 value)] vendorAssign = .ok (env,none) ∧
      Has env [("vendor@1684",u64 value),("kind@1773",u32 0)] := by
  simp [vendorAssign_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,u64,u32,
    Width.bits,Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms vendor_nondash_exec
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
