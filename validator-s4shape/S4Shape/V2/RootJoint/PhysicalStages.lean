import S4Shape.V2.RootJoint.PhysicalNormal
import S4Shape.V2.RootJoint.SpaceSearch

-- @ref LLP 0002.003#118-s4-the-route — pair trim admission and every finite scalar group before the whitespace loop.
namespace S4Shape.V2.RootJoint.Physical
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem alloc_of_effect (effect : Effect fn c t (fun _ => False) []) :
    Hoare.AllocReadEffect (fn.params.flatMap paramNames) c.frame c.state t.state := by
  have memory : t.state.mem = c.state.mem := funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1
  have initialized : t.state.initialized = c.state.initialized := funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2
  refine ⟨effect.2.2.1,memory,initialized,effect.2.2.2.2.2.2.1,?_,fun _ _ cell => effect.2.2.2.1 cell,?_⟩
  · intro name member
    simpa only [effect.1] using effect.2.2.2.2.2.2.2.1 name member (by simp)
  · obtain ⟨delta,accesses,writes⟩ := effect.2.2.2.2.2.2.2.2
    refine ⟨delta,accesses,?_⟩
    intro event member write
    by_cases zero : event.bytes = 0
    · exact zero
    · exact False.elim (writes event member write 0 (by omega))

theorem trim_normal (calls : TrimCalls) (ordered : s.base ≤ physical) (bound : physical ≤ a.n) :
    Normal a RootPhysical.trimCall trimCall
      (Ready a s count previous [("next@5638",u64 next),("$callArgument67",u64 s.base),("$callArgument68",u64 physical)]
        [("next@5638",u64 next),("physical_end@5453",u64 physical)])
      (fun t u => ∃ finish, s.base ≤ finish ∧ finish ≤ physical ∧
        Ready a s count previous [("next@5638",u64 next),("$callResult69",u64 finish)]
          [("next@5638",u64 next),("$callResult69",u64 finish)] t u) := by
  intro c d ⟨ready,pair,inputs⟩
  let cf := {c with todo := .stmt RootPhysical.trimCall :: c.todo}
  let dv := {d with todo := .stmt trimCall :: d.todo}
  obtain ⟨setup,inputF,inputV,resume⟩ := calls a s count physical next previous cf dv ordered bound
    (RootPhysical.ready_stable _ _ ready) (pair_todo pair _ _) inputs c.todo d.todo rfl rfl
  obtain ⟨t,u,⟨pathF⟩,⟨pathV⟩,⟨finish,lower,upper,afterF,afterPair,afterV,effectF,effectV⟩,tailF,tailV⟩ :=
    read_call trimmed_refines setup inputF inputV resume
  have restF : setup.frozen.rest = c.todo := (List.cons.inj setup.frozen.todo.symm).2
  have restV : setup.variant.rest = d.todo := (List.cons.inj setup.variant.todo.symm).2
  have tailF' := tailF.trans restF
  have tailV' := tailV.trans restV
  have checkedF : Checked lexerS3 a RootPhysical.trimCall c .normal [] t :=
    ⟨pathF.count,.normal pathF.steps tailF' effectF.2.1,pathF.safe,pathF.immutable⟩
  have checkedV : Checked shapeProgram a trimCall d .normal [] u :=
    ⟨pathV.count,.normal pathV.steps tailV' effectV.2.1,pathV.safe,pathV.immutable⟩
  have runF : RootPhysical.SegmentRun a RootPhysical.trimCall c .normal t :=
    ⟨checkedF,effectF.1,effectF.2.1,alloc_of_effect effectF,fun mode => by rw [tailF']⟩
  have runV : Run a trimCall d .normal u := ⟨checkedV,effectV.1,effectV.2.1,alloc_of_effect effectV⟩
  exact ⟨t,u,runF,runV,finish,lower,upper,afterF,afterPair,afterV⟩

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
end S4Shape.V2.RootJoint.Physical
