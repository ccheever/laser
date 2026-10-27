import SInline.RootFocusRead
import SInline.RootRead
import S4Shape.V2.RootJoint.EqualSource
import S4Shape.V2.RootJoint.SnapshotModel

-- @ref LLP 0002.003#118-s4-the-route — the same public initialized stack bytes justify each actual V2 top load.
namespace SInline.RootIndentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem variant_level_lengths (buffers : RootBuffers a c) (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    ∀ name, Sound (levelLengths name) (Showcase.FragmentV1.eval d.frame d.state (.len name)) := by
  intro name value supplied
  unfold levelLengths at supplied
  split at supplied
  next selected =>
    subst name
    cases supplied
    have descriptor : d.frame.buffer "levels" = .ok (Recovery.areaBuffer a .levels) := (pair.buffers "levels" (by simp)).symm.trans (root_levels buffers)
    simp [Showcase.FragmentV1.eval,descriptor,Recovery.areaBuffer,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
  next absent => contradiction

theorem variant_top_fetch (buffers : RootBuffers a c) (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (stack : IndentStack a c a.scratch count paid) (equal : levelIndent c a.scratch (count-1) = indent) :
    FetchSound inlineProgram a d.frame d.state.mem d.state.initialized (topFetch count indent) := by
  have descriptor : d.frame.buffer "levels" = .ok (Recovery.areaBuffer a .levels) := (pair.buffers "levels" (by simp)).symm.trans (Recovery.area_facts buffers .levels).descriptor
  have sound := RecordMemoryLockstep.program_transport
    (Recovery.recordLookup_sound (RecordMemoryLockstep.facts_at_frame (Recovery.area_facts buffers .levels) descriptor))
  intro state name idx field i value check mem initialized evaluated fetched
  unfold topFetch at fetched
  split at fetched
  next inside =>
    rcases inside with ⟨rfl,rfl,rfl⟩
    cases fetched
    have index : count-1 < 5793 := by have := stack.1; have := stack.2.1; omega
    let addr := Recovery.address a .levels (count-1) 0
    have lookup : Recovery.recordLookup (Recovery.areaBuffer a .levels) (Recovery.areaLayout .levels)
        "levels" (count-1) "indent" = .ok (Recovery.areaBuffer a .levels,Recovery.indentField,addr) := by
      simp [Recovery.recordLookup,Recovery.areaBuffer,Recovery.areaLayout,Recovery.levelLayout,
        Recovery.indentField,Recovery.address,addr,index,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
    have addrEq : Recovery.address a .levels (count-1) 0 = a.scratch+BitVec.ofNat 64 (16*(count-1)) := by
      simp [Recovery.address,Recovery.areaBuffer,Recovery.areaLayout,Recovery.levelLayout,BitVec.ofNat_add,Nat.mul_comm]
    have actualInit : initializedRange state addr 8 = true := by
      apply List.all_eq_true.mpr
      intro j member
      have bound := List.mem_range.mp member
      rw [initialized]
      have same := (RecordByteLockstep.fields buffers pair.memory .levels (count-1) 0 8 index (by decide +kernel) j bound).2
      dsimp only [Projection.config] at same
      change d.state.initialized (addr+BitVec.ofNat 64 j) = true
      rw [←same]
      simpa only [addrEq,LevelField.field,Nat.add_zero] using
        initialized_level_field c a.scratch (count-1) count .indent stack.2.2.2.1
          (by have := stack.1; omega) j bound
    refine ⟨Recovery.areaBuffer a .levels,Recovery.indentField,addr,
      sound.readAddress state _ _ _ _ _ _ _ evaluated lookup actualInit,?_,
      sound.readAllowed state _ _ _ _ _ _ _ lookup actualInit⟩
    have valueEqual := RecordByteLockstep.indent buffers pair.memory .levels (count-1) index
    dsimp only [Projection.config] at valueEqual
    rw [mem,←valueEqual]
    change Value.bits .w64 _ = u64 indent
    rw [←equal]
    unfold levelIndent u64
    rw [BitVec.ofNat_toNat]
    simp only [addrEq,Width.bits]
  next absent => contradiction

#print axioms variant_top_fetch
end SInline.RootIndentation
