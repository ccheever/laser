import S4Shape.V2.RootMemory.AttributeSetup

-- @ref LLP 0002.003#118-s4-the-route — evaluate the exact classification tests before replaying attribute writes.
namespace S4Shape.V2.RootMemory.AttributeCondition
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem frozen_condition_exec (first second : Nat) :
    ∃ env', Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals keep Hoare.CoreRules.Symbolic.noLengths
      [("s@5117.first",u32 first),("s@5117.second",u32 second)] attrPrep = .ok (env',none) ∧
      Hoare.CoreRules.Symbolic.eval env' Hoare.CoreRules.Symbolic.noLengths attrCond = .ok (.bool (decide (BitVec.ofNat 32 first ≠ 1 ∨ BitVec.ofNat 32 second ≠ 33))) := by
  by_cases ef : BitVec.ofNat 32 first = (1 : BitVec 32)
  all_goals by_cases es : BitVec.ofNat 32 second = (33 : BitVec 32)
  all_goals
    simp [attrPrep,attrCond,attributes,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
      LaserFragment.fn_935,LaserFragment.stmt_935_0,Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,
      keep,u32,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      unsigned_eq,bits_beq,ef,es,Value.asBool,BEq.beq,instBEqWidth.beq,Width.bits]
  all_goals simp_all [Hoare.CoreRules.Symbolic.read,Option.toExcept,bits_beq]

theorem literal_preparation (first second : Nat) :
    Symbolic.exec shapeRoot.locals keep Symbolic.noLengths
      [("s@5117.first",u32 first),("s@5117.second",u32 second)] AttributeCode.preparation =
        .ok ([("s@5117.first",u32 first),("s@5117.second",u32 second)],none) := rfl

theorem literal_condition (first second : Nat) :
    Symbolic.eval [("s@5117.first",u32 first),("s@5117.second",u32 second)] Symbolic.noLengths
      AttributeCode.condition = .ok (.bool (decide (BitVec.ofNat 32 first ≠ 1 ∨ BitVec.ofNat 32 second ≠ 33))) := by
  rw [AttributeCode.condition_shape]
  by_cases ef : BitVec.ofNat 32 first = (1 : BitVec 32)
  all_goals by_cases es : BitVec.ofNat 32 second = (33 : BitVec 32)
  all_goals simp [Symbolic.eval,Symbolic.read,u32,unsigned_eq,bits_beq,ef,es,Value.asBool,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  all_goals simp_all only [← BitVec.toNat_inj,BitVec.toNat_ofNat]
  all_goals change first % 4294967296 ≠ 1 at ef
  all_goals simp_all

#print axioms frozen_condition_exec
#print axioms literal_condition
end S4Shape.V2.RootMemory.AttributeCondition
