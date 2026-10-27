import SInline.RootLevelRead
import S4Shape.V2.RootJoint.PopCode
import Validator.Showcase.LexerCore.RootIndentScan.PopLoop

-- @ref LLP 0002.003#118-s4-the-route — initialized public attribute bytes justify the actual literal pop-body load.
namespace SInline.RootIndentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem variant_attribute_fetch (buffers : RootBuffers a c) (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (stack : IndentStack a c a.scratch count paid) (equal : levelAttribute a c (count-1) = flag) :
    FetchSound inlineProgram a d.frame d.state.mem d.state.initialized (topAttributeFetch count flag) := by
  have descriptor : d.frame.buffer "levels" = .ok (Recovery.areaBuffer a .levels) := (pair.buffers "levels" (by simp)).symm.trans (Recovery.area_facts buffers .levels).descriptor
  have sound := RecordMemoryLockstep.program_transport
    (Recovery.recordLookup_sound (RecordMemoryLockstep.facts_at_frame (Recovery.area_facts buffers .levels) descriptor))
  intro state name idx field i value check mem initialized evaluated fetched
  unfold topAttributeFetch at fetched
  split at fetched
  next inside =>
    rcases inside with ⟨rfl,rfl,rfl⟩
    cases fetched
    have index : count-1 < 5793 := by have := stack.1; have := stack.2.1; omega
    let addr := Recovery.address a .levels (count-1) 8
    have lookup : Recovery.recordLookup (Recovery.areaBuffer a .levels) (Recovery.areaLayout .levels)
        "levels" (count-1) "attributes" = .ok (Recovery.areaBuffer a .levels,Recovery.attributeField,addr) := by
      simp [Recovery.recordLookup,Recovery.areaBuffer,Recovery.areaLayout,Recovery.levelLayout,
        Recovery.attributeField,Recovery.address,addr,index,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
    have addrEq : Recovery.address a .levels (count-1) 8 = a.scratch+BitVec.ofNat 64 (16*(count-1)+8) := by
      simp [Recovery.address,Recovery.areaBuffer,Recovery.areaLayout,Recovery.levelLayout,BitVec.ofNat_add,Nat.mul_comm,BitVec.add_assoc]
    have actualInit : initializedRange state addr 1 = true := by
      apply List.all_eq_true.mpr
      intro j member
      have bound := List.mem_range.mp member
      rw [initialized]
      have same := (RecordByteLockstep.fields buffers pair.memory .levels (count-1) 8 1 index (by decide +kernel) j bound).2
      dsimp only [Projection.config] at same
      change d.state.initialized (addr+BitVec.ofNat 64 j) = true
      rw [←same]
      simpa only [addrEq,LevelField.field,Nat.add_zero] using
        initialized_level_field c a.scratch (count-1) count .attributes stack.2.2.2.1
          (by have := stack.1; omega) j bound
    refine ⟨Recovery.areaBuffer a .levels,Recovery.attributeField,addr,
      sound.readAddress state _ _ _ _ _ _ _ evaluated lookup actualInit,?_,
      sound.readAllowed state _ _ _ _ _ _ _ lookup actualInit⟩
    have valueEqual := RecordByteLockstep.attributes buffers pair.memory .levels (count-1) index
    dsimp only [Projection.config] at valueEqual
    rw [mem,←valueEqual]
    rw [←equal]
    simp [Recovery.attributeField,Ty.read,addrEq,levelAttribute,Nat.mul_comm]

  next absent => contradiction

#print axioms variant_attribute_fetch
end SInline.RootIndentation
