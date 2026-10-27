import SInline.RootNormal
import S4Shape.V2.RootJoint.PhysicalStages

-- @ref LLP 0002.003#118-s4-the-route — close trim, position and tab setup with the actual inline helper and shared scalar-certificate lifting.
namespace SInline.RootNormal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Physical
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem trim_normal (ordered : s.base ≤ physical) (bound : physical ≤ a.n) :
    Normal a RootPhysical.trimCall trimCall
      (Ready a s count previous [("next@5638",u64 next),("$callArgument67",u64 s.base),("$callArgument68",u64 physical)]
        [("next@5638",u64 next),("physical_end@5453",u64 physical)])
      (fun t u => ∃ finish, s.base ≤ finish ∧ finish ≤ physical ∧
        Ready a s count previous [("next@5638",u64 next),("$callResult69",u64 finish)]
          [("next@5638",u64 next),("$callResult69",u64 finish)] t u) := by
  intro c d ⟨ready,pair,inputs,live⟩
  let cf := {c with todo := .stmt RootPhysical.trimCall :: c.todo}
  let dv := {d with todo := .stmt trimCall :: d.todo}
  obtain ⟨t,u,⟨pathF⟩,⟨pathV⟩,⟨finish,lower,upper,afterF,afterPair,afterV,effectF,effectV⟩,tailF',tailV'⟩ :=
    RootTrim.trim_direct a s count physical next previous cf dv ordered bound
      (RootPhysical.ready_stable _ _ ready) (pair_todo pair _ _) (Split.live_todo live _) inputs rfl rfl
  have checkedF : Checked lexerS3 a RootPhysical.trimCall c .normal [] t :=
    ⟨pathF.count,.normal pathF.steps tailF' effectF.2.1,pathF.safe,pathF.immutable⟩
  have checkedV : Checked inlineProgram a trimCall d .normal [] u :=
    ⟨pathV.count,.normal pathV.steps tailV' effectV.2.1,pathV.safe,pathV.immutable⟩
  have runF : RootPhysical.SegmentRun a RootPhysical.trimCall c .normal t :=
    ⟨checkedF,effectF.1,effectF.2.1,alloc_of_effect effectF,fun mode => by rw [tailF']⟩
  have runV : RootRun.Run a trimCall d .normal u := ⟨checkedV,effectV.1,effectV.2.1,alloc_of_effect effectV⟩
  exact ⟨t,u,runF,runV,finish,lower,upper,afterF,afterPair,afterV,Split.live_after live effectV⟩

theorem end_normal (s : LexState) (count next finish : Nat) :
    Normal a RootPhysical.endSetup endSetup
      (Ready a s count previous [("next@5638",u64 next),("$callResult69",u64 finish)]
        [("next@5638",u64 next),("$callResult69",u64 finish)])
      (Ready a s count previous [("next@5638",u64 next),("end@5725",u64 finish)]
        [("next@5638",u64 next),("end@5725",u64 finish)]) := by
  apply scalar (RootPhysical.end_setup a s count next finish)
    (output := ("end@5725",u64 finish)::[("next@5638",u64 next),("$callResult69",u64 finish)] ++ RootPhysical.env a s count)
  · have shape : endSetup = RootSplit.left positionCode := rfl
    rw [shape]
    simp [RootSplit.left,positionCode,Symbolic.exec,Symbolic.eval,Symbolic.read,RootPhysical.rootParams,
      declEnd,u64,Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simp [RootPhysical.env,LexState.values,Symbolic.read,Option.toExcept]

theorem position_normal (s : LexState) (count next finish : Nat) :
    Normal a RootPhysical.posSetup posSetup
      (Ready a s count previous [("next@5638",u64 next),("end@5725",u64 finish)]
        [("next@5638",u64 next),("end@5725",u64 finish)])
      (Ready a s count previous
        [("next@5638",u64 next),("end@5725",u64 finish),("pos@5780",u64 s.base),("$initializer72",.bool false)]
        [("next@5638",u64 next),("end@5725",u64 finish),("pos@5780",u64 s.base)]) := by
  apply scalar (RootPhysical.pos_setup a s count next finish)
    (output := ("pos@5780",u64 s.base)::[("next@5638",u64 next),("end@5725",u64 finish)] ++ RootPhysical.env a s count)
  · have shape : posSetup = RootSplit.right positionCode := rfl
    rw [shape]
    simp [RootSplit.right,positionCode,Symbolic.exec,Symbolic.eval,Symbolic.read,RootPhysical.env,LexState.values,
      RootPhysical.rootParams,declPos,u64,Ty.accepts,BEq.beq,instBEqWidth.beq,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simp [RootPhysical.env,LexState.values,Symbolic.read,Option.toExcept]

theorem tab_normal (s : LexState) (count next finish : Nat) :
    Normal a RootPhysical.tabSetup tabSetup
      (Ready a s count previous
        [("next@5638",u64 next),("end@5725",u64 finish),("pos@5780",u64 s.base),("$initializer72",.bool false)]
        [("next@5638",u64 next),("end@5725",u64 finish),("pos@5780",u64 s.base)])
      (Ready a s count previous (RootPhysical.lineLocals s.base finish next false)
        (RootPhysical.lineLocals s.base finish next false)) := by
  apply scalar (RootPhysical.tab_setup a s count next finish)
    (output := ("tab@5805",.bool false)::[("next@5638",u64 next),("end@5725",u64 finish),("pos@5780",u64 s.base)] ++ RootPhysical.env a s count)
  · exact tab_exec _ _
  · simp [RootPhysical.env,RootPhysical.lineLocals,LexState.values,Symbolic.read,Option.toExcept]


#print axioms trim_normal
end SInline.RootNormal
