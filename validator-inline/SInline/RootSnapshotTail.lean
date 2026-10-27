import SInline.RootSnapshotLoop
import SInline.RootStageBlocksNamed
import SInline.RootPathSeq
import S4Shape.V2.RootJoint.SnapshotSetup

-- @ref LLP 0002.003#118-s4-the-route — compose setup, the paired saved-stack loop and refusal initialization into the actual SnapshotCopy.snapshot tail.
namespace SInline.RootSnapshotCopy
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem inputs_kept (inputs : Inputs c xs) (kept : Keeps names c t)
    (included : ∀ nv ∈ xs, nv.1 ∈ names) : Inputs t xs := by
  intro nv member
  rw [kept nv.1 (included nv member)]
  exact inputs nv member

theorem tail_replay (a : EntryInput) (c d : Config) (s : LexState) (count depth : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count s.base) (depthBound : depth ≤ s.base)
    (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (savedReads : Inputs c [("saved_count@6571",u64 count),("saved_depth@6599",u64 depth)]) :
    ∃ t u, Checked lexerS3 a (right Snapshot.snapshot) c .normal [] t ∧
      Nonempty (RootPath.Prefix (rootWrites a) {d with todo := .stmt (right SnapshotCopy.snapshot) :: d.todo} u) ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Effect inlineRoot d u (rootWrites a) ∧
      Current a t s count ∧ IndentStack a t a.scratch count s.base ∧ SavedSnapshot a t count depth s.base ∧
      Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps refusalKeep c t ∧ Keeps refusalKeep d u ∧
      Inputs t [("refusal@6753",u32 0)] ∧ Inputs u [("refusal@6753",u32 0)] ∧ u.todo = d.todo := by
  have startF : Inputs c (rangeEnv count) := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact current.2.2.2.2.1 _ (by simp)
  have startV : Inputs d (rangeEnv count) := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals liveV.shape "count@5214" (by decide +kernel)).symm.trans
      ((pair.reads "count@5214" (by simp [Stages.readNames,Stages.coreNames])).symm.trans
        (startF ("count@5214",u64 count) (by simp [rangeEnv])))
  let restF := Task.stmt (right (right Snapshot.snapshot)) :: c.todo
  let restV := Task.stmt (right (right SnapshotCopy.snapshot)) :: d.todo
  obtain ⟨p,q,setupF,setupV,e1,f1,pair1,k1,l1,a1,b1⟩ := RootStageBlocks.pure a
    {c with todo := restF} {d with todo := restV} Snapshot.copySetup SnapshotCopy.copySetup
    _ _ _ _ (Split.live_todo current.2.1 _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _) startF startV
    (Setup.setup_execF count) (Setup.setup_execV count)
  have firstInputsF := inputs_of_agrees a1 (xs := rangeAfter count) (by simp [rangeAfter,rangeEnv,CoreRules.Symbolic.read,Option.toExcept])
  have firstInputsV := inputs_of_agrees b1 (xs := Setup.setupV count) (by simp [Setup.setupV,rangeEnv,CoreRules.Symbolic.read,Option.toExcept])
  let cursorRestF := Task.stmt copyLoop :: Task.stmt Snapshot.refusalSetup :: c.todo
  let cursorRestV := Task.stmt loop :: Task.stmt SnapshotCopy.refusalSetup :: d.todo
  obtain ⟨r,v,cursorF,cursorV,e2,f2,pair2,k2,l2,a2,b2⟩ := RootStageBlocks.pure a
    {p with todo := cursorRestF} {q with todo := cursorRestV} Snapshot.cursorSetup SnapshotCopy.cursorSetup
    _ _ _ _ (Split.live_todo (Split.live_after (Split.live_todo current.2.1 _) e1) _) (AttributeStep.pair_todo pair1 _ _) (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _)
    firstInputsF firstInputsV (Setup.cursor_execF count) (Setup.cursor_execV count)
  have inputsF := inputs_of_agrees a2 (xs := copyHeaderEnv 0 count)
    (by simp [rangeAfter,rangeEnv,copyHeaderEnv,CoreRules.Symbolic.read,Option.toExcept])
  have inputsV := inputs_of_agrees b2 (xs := headerV 0 count)
    (by simp [Setup.setupV,rangeEnv,headerV,CoreRules.Symbolic.read,Option.toExcept])
  have pureEffect := e1.trans e2
  have pureKept := k1.trans k2
  have cm2 := current_after_scalar current pureEffect (immutable_trans setupF.immutable cursorF.immutable) (Keeps.state pureKept)
  have sm2 := stack_after_pure pureEffect stack
  let loopRestF := Task.stmt Snapshot.refusalSetup :: c.todo
  let loopRestV := Task.stmt SnapshotCopy.refusalSetup :: d.todo
  obtain ⟨m,n,loopF,⟨loopV⟩,e3,f3,pair3,stack3,saved3,k3,l3,tail3⟩ := Loop.replay a
    {r with todo := loopRestF} {v with todo := loopRestV} count s.base
    (Split.live_todo cm2.2.1 _) cm2.1 sm2 (AttributeStep.pair_todo pair2 _ _)
    (Split.live_todo (Split.live_after (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _) f2) _) inputsF inputsV
  have cm3 := current_after_saved cm2 e3 loopF.immutable k3
  have protectedNames : ∀ name ∈ Stages.readNames (.lineTail base), name ∈ refusalKeep := by
    intro name member
    have kept := StageBlocks.line_names name member
    have different : name ≠ "refusal@6753" := by
      simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) |
        (rfl | rfl | rfl | rfl) <;> decide
    simpa [refusalKeep,different] using kept
  have params : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ refusalKeep := by
    simp [LaserFragment.fn_935,paramNames,refusalKeep,keep]
  obtain ⟨t,u,lastF,lastV,e4,f4,pair4,k4,l4,a4,b4⟩ := RootStageBlocks.pure_named a
    {m with todo := c.todo} {n with todo := d.todo} Snapshot.refusalSetup SnapshotCopy.refusalSetup
    _ _ _ _ refusalKeep protectedNames params (Split.live_todo cm3.2.1 _) (AttributeStep.pair_todo pair3 _ _)
    (Split.live_todo (Split.live_after (Split.live_todo (Split.live_after (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _) f2) _) f3) _)
    (by intro nv member; contradiction) (by intro nv member; contradiction) Setup.refusal_execF Setup.refusal_execV
  have cm4 := current_after_scalar cm3 e4 lastF.immutable (fun name member => k4 name (by
    have := state_keep_subset name member
    have different : name ≠ "refusal@6753" := by
      simp only [stateKeep,LexState.names,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with ((rfl | rfl) | (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl)) |
        (rfl | rfl | rfl | rfl | rfl | rfl) <;> decide
    simpa [refusalKeep,different] using this))
  have keptF : Keeps refusalKeep c t := by
    intro name member
    have included := (List.mem_filter.mp member).1
    exact (k4 name member).trans ((k3 name included).trans (pureKept name included))
  have keptV : Keeps refusalKeep d u := by
    intro name member
    have included := (List.mem_filter.mp member).1
    exact (l4 name member).trans ((l3 name included).trans ((l2 name included).trans (l1 name included)))
  have allF : Checked lexerS3 a (right Snapshot.snapshot) c .normal [] t := by
    change Checked lexerS3 a (.seq Snapshot.copySetup (.seq (.seq Snapshot.cursorSetup copyLoop) Snapshot.refusalSetup)) c .normal [] t
    exact checked_seq setupF (checked_seq (checked_seq cursorF loopF) lastF)
  have loopPrefix : RootPath.Prefix (rootWrites a) {v with todo := .stmt loop :: loopRestV} n := loopV
  have cursorLoop := RootPath.variant_seq {q with todo := loopRestV} v n SnapshotCopy.cursorSetup loop cursorV
    (CallLockstep.effect_bytes (f2.weaken (fun _ h => h.elim))) loopPrefix
  have suffix := RootPath.variant_seq_prefix {q with todo := d.todo} n u (.seq SnapshotCopy.cursorSetup loop) SnapshotCopy.refusalSetup
    cursorLoop tail3
    (⟨lastV.count,lastV.segment.path,CallLockstep.effect_bytes (f4.weaken (fun _ h => h.elim))⟩)
  have whole := RootPath.variant_seq d q u SnapshotCopy.copySetup (.seq (.seq SnapshotCopy.cursorSetup loop) SnapshotCopy.refusalSetup) setupV
    (CallLockstep.effect_bytes (f1.weaken (fun _ h => h.elim))) suffix
  have allV : RootPath.Prefix (rootWrites a) {d with todo := .stmt (right SnapshotCopy.snapshot) :: d.todo} u := whole
  have saved : SavedSnapshot a t count depth s.base := by
    refine ⟨stack_after_pure e4 saved3,depthBound,?_⟩
    apply inputs_kept savedReads keptF
    simp [refusalKeep,keep]
  refine ⟨t,u,allF,⟨allV⟩,
    (pureEffect.weaken (fun _ h => h.elim)).trans ((e3.weaken (fun _ h => saved_writes_root h)).trans (e4.weaken (fun _ h => h.elim))),
    ((f1.trans f2).weaken (fun _ h => h.elim)).trans ((f3.weaken (fun _ h => saved_writes_root h)).trans (f4.weaken (fun _ h => h.elim))),
    cm4,stack_after_pure e4 stack3,saved,pair4,keptF,keptV,?_,?_,?_⟩
  · exact inputs_of_agrees a4 (by simp [CoreRules.Symbolic.read,Option.toExcept])
  · exact inputs_of_agrees b4 (by simp [CoreRules.Symbolic.read,Option.toExcept])
  · cases lastV.segment <;> assumption

#print axioms tail_replay
end SInline.RootSnapshotCopy
