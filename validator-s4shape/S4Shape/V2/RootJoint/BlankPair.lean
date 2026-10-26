import S4Shape.V2.RootJoint.BlankCertificates
import S4Shape.V2.RootJoint.PublicSource
import Validator.Showcase.LexerCore.Helpers

-- @ref LLP 0002.003#118-s4-the-route — one paired blank/comment execution preserves root resources and both real loop exits.
namespace S4Shape.V2.RootJoint.Physical.Blank
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem current_base (cur : RootSplit.Current a c s count) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : Hoare.AllocReadEffect RootPhysical.Blank.names c.frame c.state t.state)
    (base : Nat) (bound : base ≤ a.n) (readBase : t.frame.read t.state "s@5117.base" = .ok (u64 base)) :
    RootSplit.Current a t {s with base := base} count := by
  rcases cur with ⟨buf,live,scope,bounded,reads,tokens,refs⟩
  have bounded' : ({s with base := base} : LexState).Bounded a := by
    rcases bounded with ⟨tok,nref,depth,line,oldBase,seen,first,second⟩
    exact ⟨tok,nref,depth,line,bound,seen,first,second⟩
  refine ⟨RootPhysical.root_buffers_same buf frame effect.memory effect.initialized,
    RootPhysical.alloc_live live frame callers effect,callers.trans scope,bounded',?_,
    tokenPrefix_of_same_bytes tokens effect.memory effect.initialized,
    RootPhysical.refusal_same refs effect.memory effect.initialized⟩
  intro nv member
  simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl)
  all_goals first
    | exact readBase
    | (rw [frame,effect.params _ (by simp [RootPhysical.Blank.names])]; exact reads _ (by simp [LexState.values]))

theorem branch_pair (a : EntryInput) (s : LexState) (count pos finish next : Nat) (tab : Bool)
    (c d : Config) (h : Ready a s count previous (RootPhysical.lineLocals pos finish next tab)
      (RootPhysical.lineLocals pos finish next tab) c d)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) (nextBound : next ≤ a.n) :
    ∃ t u, let b := RootPhysical.Blank.flag a c.state.mem pos finish
      RootPhysical.SegmentRun a RootPhysical.blankBranch c (if b then .continueLoop else .normal) t ∧
      Run a blankBranch d (if b then .continueLoop else .normal) u ∧
      Ready a (if b then {s with base := next} else s) count previous
        (RootPhysical.lineLocals pos finish next tab) (RootPhysical.lineLocals pos finish next tab) t u ∧
      (∀ mode, loopExit mode u.todo = loopExit mode d.todo) := by
  obtain ⟨ready,pair,inputs⟩ := h
  have source := RootPhysical.root_source ready.1.1
  let known : Symbolic.Env := [("pos@5780",u64 pos),("end@5725",u64 finish),
    ("next@5638",u64 next),("s@5117.base",u64 s.base)]
  have inputsF : Inputs c known := by
    intro nv member
    simp only [known,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact ready.2 _ (by simp [RootPhysical.lineLocals])
    · exact ready.2 _ (by simp [RootPhysical.lineLocals])
    · exact ready.2 _ (by simp [RootPhysical.lineLocals])
    · exact ready.1.2.2.2.2.1 _ (by simp [LexState.values])
  have inputsV : Inputs d known := by
    intro nv member
    simp only [known,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;> exact inputs _ (by simp [RootPhysical.lineLocals,RootPhysical.env,LexState.values])
  have flagSame : RootPhysical.Blank.flag a d.state.mem pos finish = RootPhysical.Blank.flag a c.state.mem pos finish := by
    have first := (pair.memory _ (source_public source pos (by omega))).1
    have second := (pair.memory _ (source_public source (pos+1) (by omega))).1
    simp only [RootPhysical.Blank.flag,← first,← second]
  obtain ⟨outF,execF,readBaseF⟩ := RootPhysical.Blank.branch_exec a c.state.mem known s.base pos finish next
    source.1.1.1 ordered bound (by rfl) (by rfl) (by rfl) (by rfl)
  obtain ⟨outV,execV,readBaseV⟩ := branch_exec a d.state.mem known s.base pos finish next
    source.1.1.1 ordered bound (by rfl) (by rfl) (by rfl) (by rfl)
  rw [flagSame] at execV readBaseV
  have viewLive : LiveFrame LaserFragment.fn_935 (RootPhysical.view c.frame c.state) := by
    have scope := ready.1.2.2.1
    cases c with | mk state frame todo callers => cases scope; exact Split.live_todo ready.1.2.1 []
  obtain ⟨t,checkedF,frameF,effectF,agreeF,stackF⟩ := RootPhysical.root_exec_sound a (helper_summaries a)
    c.state.mem RootPhysical.Blank.names (by decide) RootPhysical.blankBranch c known outF
    (if RootPhysical.Blank.flag a c.state.mem pos finish then .continueLoop else .normal)
    (agrees_of_inputs inputsF) ⟨source,viewLive,rfl⟩ ready.1.2.2.1 execF
  have sourceV := variant_source source pair
  obtain ⟨u,checkedV,frameV,effectV,agreeV,stackV⟩ := IdentProof.range_read_exec_sound d pair.live.shape
    pair.live.distinct sourceV pair.bufferDistinct _ (IdentProof.v_source_fetch sourceV)
    (Simple.agrees_of_inputs inputsV) (fun b member => (pair.live.bounds b member).1) pair.live.fresh
    (by rw [pair.live.function]; decide) (by simp [pair.callers]) execV
  let b := RootPhysical.Blank.flag a c.state.mem pos finish
  have checkF : Checked lexerS3 a RootPhysical.blankBranch c (if b then .continueLoop else .normal) [] t := by
    cases hb : b <;> simpa [b,hb,Symbolic.Flow.exit,Symbolic.Flow.values] using checkedF
  have checkV : Checked shapeProgram a blankBranch d (if b then .continueLoop else .normal) [] u := by
    cases hb : b <;> simpa [Hoare.Checked,Checked,b,hb,Hoare.Symbolic.Flow.exit,Hoare.Symbolic.Flow.values] using checkedV
  have callersF : t.callers = c.callers := by cases hb : b <;> simp only [hb,Bool.false_eq_true,↓reduceIte] at checkF <;> cases checkF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases hb : b <;> simp only [hb,Bool.false_eq_true,↓reduceIte] at checkV <;> cases checkV.segment <;> assumption
  have baseBound : (if b then next else s.base) ≤ a.n := by
    split
    · exact nextBound
    · exact ready.1.2.2.2.1.2.2.2.2.1
  have current := current_base ready.1 frameF callersF effectF (if b then next else s.base) baseBound (agreeF _ _ readBaseF)
  have current' : RootSplit.Current a t (if b then {s with base := next} else s) count := by
    cases hb : b <;> simpa [hb] using current
  have readyF : RootPhysical.Ready a (if b then {s with base := next} else s) count (RootPhysical.lineLocals pos finish next tab) t :=
    ⟨current',RootPhysical.alloc_inputs ready.2 frameF effectF (by simp [RootPhysical.lineLocals,RootPhysical.Blank.names])⟩
  have afterPair : Stages.StatePair a (.header previous) t u := by
    refine ⟨?_,?_,RootPhysical.alloc_live pair.live frameV callersV effectV,callersV.trans pair.callers,?_,?_⟩
    · intro addr member
      rw [effectF.memory,effectF.initialized,effectV.memory,effectV.initialized]
      exact pair.memory addr member
    · intro name member; rw [frameF,frameV]; exact pair.buffers name member
    · intro name member
      by_cases base : name = "s@5117.base"
      · subst name
        exact (agreeF _ _ readBaseF).trans (agreeV _ _ readBaseV).symm
      · have kept : name ∈ RootPhysical.Blank.names := by
          simp only [Stages.readNames,Stages.coreNames,List.mem_cons,List.not_mem_nil,or_false] at member
          rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
            simp_all [RootPhysical.Blank.names]
        rw [frameF,frameV,effectF.params name kept,effectV.params name kept]
        exact pair.reads name member
    · rw [frameV]; exact pair.bufferDistinct
  have afterV : Inputs u (RootPhysical.lineLocals pos finish next tab ++ RootPhysical.env a (if b then {s with base := next} else s) count) :=
    Inputs.join (RootPhysical.alloc_inputs inputs.append.1 frameV effectV (by simp [RootPhysical.lineLocals,RootPhysical.Blank.names]))
      (variant_env afterPair (RootPhysical.ready_env readyF).append.2)
  have stackF' : ∀ mode, loopExit mode t.todo = loopExit mode c.todo := by
    cases hb : b
    · intro mode; simp only [hb,Bool.false_eq_true,↓reduceIte] at checkF; cases checkF.segment with | normal _ rest _ => rw [rest]
    · simpa [b,hb,Symbolic.ExitStack] using stackF
  have stackV' : ∀ mode, loopExit mode u.todo = loopExit mode d.todo := by
    cases hb : b
    · intro mode; simp only [hb,Bool.false_eq_true,↓reduceIte] at checkV; cases checkV.segment with | normal _ rest _ => rw [rest]
    · simpa [b,hb,Hoare.Symbolic.ExitStack] using stackV
  exact ⟨t,u,⟨checkF,frameF,callersF,RootPhysical.alloc_restrict effectF (by simp [RootPhysical.rootParams,RootPhysical.Blank.names]),stackF'⟩,
    ⟨checkV,frameV,callersV,RootPhysical.alloc_restrict effectV (by simp [RootPhysical.rootParams,RootPhysical.Blank.names])⟩,
    ⟨readyF,afterPair,afterV⟩,stackV'⟩

#print axioms branch_pair
end S4Shape.V2.RootJoint.Physical.Blank
