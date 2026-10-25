import Validator.Showcase.LexerCore.ScanIdentPunct.PunctAtoms

/-!
[observed] The punctuation code is checked for zero before cursor/depth updates.
[inferred] Its one/two-byte charge justifies the following size guard.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — refusal and punctuation progress setup.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem punct_result_exec (code : Nat) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("$callResult377",u32 code)] punctResult =
      .ok (env,none) ∧ Has env [("$assignmentRhs378",u32 code)] := by
  simp [punctResult_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,u32,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem punct_kind_exec (code : Nat) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("$assignmentRhs378",u32 code)] punctKind =
      .ok (env,none) ∧ Has env [("kind@1773",u32 code)] := by
  simp [punctKind_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,u32,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem punct_check_exec (code : Nat) (bound : code ≤ 41) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("kind@1773",u32 code)] punctCheckPrep =
      .ok (env,none) ∧ Symbolic.eval env Symbolic.noLengths
        (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft379") (.local "$equalityRight380"))) =
        .ok (.bool (decide (code = 0))) := by
  have eq0 : BitVec.ofNat 32 code = (0#32) ↔ code = 0 := by
    rw [←BitVec.toNat_inj]
    simp [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show code < 2^32 by omega)]
  simp [punctCheckPrep_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,scanKeep,scanReadonly,u32,
    Ty.accepts,Value.asBool,unsigned_eq,Width.bits,eq0,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

def punctStep (code : Nat) : Nat := if code ≤ 22 then 2 else 1

theorem punct_advance_prep_exec (cursor code : Nat) (bound : code ≤ 41) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("i@1393",u64 cursor),("kind@1773",u32 code)] punctAdvancePrep = .ok (env,none) ∧
      Has env [("$compoundPlace381",u64 cursor),("$assignmentRhs385",u64 (punctStep code)),("kind@1773",u32 code)] := by
  by_cases pair : code ≤ 22 <;>
    simp [punctAdvancePrep_shape,punctStep,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,Has,scanKeep,scanReadonly,u64,u32,
      Ty.accepts,Value.asBool,unsigned_le,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show code < 2^32 by omega),pair,
      BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem punct_add_exec (cursor stepSize : Nat)
    (safe : safeResult .add .unsigned (u64 cursor) (u64 stepSize) 0 9007199254740991 = .ok true) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals (postRO++["s@1319.depth","kind@1773"]) Symbolic.noLengths
      [("$compoundPlace381",u64 cursor),("$assignmentRhs385",u64 stepSize)] punctAdd = .ok (env,none) ∧
      Has env [("i@1393",u64 (cursor+stepSize))] := by
  let env : Env := [("$compoundPlace381",u64 cursor),("$assignmentRhs385",u64 stepSize)]
  have guard : Symbolic.exec LaserFragment.fn_934.locals (postRO++["s@1319.depth","kind@1773"]) Symbolic.noLengths env
      (.guard (.safe .add .unsigned (.local "$compoundPlace381") (.local "$assignmentRhs385") 0 9007199254740991)
        ⟨"lexer.lsr",166,7,[]⟩ "E_OVERFLOW") = .ok (env,none) := by
    apply Symbolic.pure_guard
    simpa [Symbolic.eval,Symbolic.read_cons,env,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure] using
      congrArg (fun x => x.map Value.bool) safe
  have assign : Symbolic.exec LaserFragment.fn_934.locals (postRO++["s@1319.depth","kind@1773"]) Symbolic.noLengths env
      (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace381") (.local "$assignmentRhs385"))) =
      .ok (("i@1393",u64 (cursor+stepSize))::env,none) := by
    apply Symbolic.pure_assign (value := u64 (cursor+stepSize))
    · simp [Symbolic.eval,Symbolic.read_cons,env,u64,unsigned_add,Width.bits,←BitVec.ofNat_add,
        Bind.bind,Except.bind,Pure.pure,Except.pure]
    · exact decl_3
    · simp [postRO,extra,scanReadonly]
    · rfl
  refine ⟨("i@1393",u64 (cursor+stepSize))::env,?_,?_⟩
  · rw [punctAdd_shape]
    exact Symbolic.pure_seq guard assign
  · simp [Has,Symbolic.read_cons]
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
