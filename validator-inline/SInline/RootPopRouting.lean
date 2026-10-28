import SInline.RootPopPrepare
import S4Shape.V2.RootJoint.PopRouting

-- @ref LLP 0002.003#118-s4-the-route — pair both short-circuit exception routes while retaining all source pop resources.
namespace SInline.RootIndentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation S4Shape.V2.RootJoint.Indentation.Pop RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

abbrev parked := S4Shape.V2.RootJoint.Indentation.Pop.parked
def reinsertV : Stmt := RootCode.rewrite S4Shape.V2.RootJoint.Indentation.Pop.reinsertV
def dedentV : Stmt := RootCode.rewrite S4Shape.V2.RootJoint.Indentation.Pop.dedentV

theorem route (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (depth kept popped : Nat) (flag : Bool)
    (ready : PoppedReady a c l s depth kept popped flag) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (inputsV : Inputs d (popTestEnv kept popped (l.pos-s.base) l.header.count flag))
    (todoV : d.todo = .stmt afterPopV :: afterIndentTasksV (RootCode.marker l.header.s.base a.n))
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (indent64 : l.pos-s.base < 2^64) :
    ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
      PoppedReady a (parked a t l) l s depth kept popped flag ∧ Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      Inputs u (popTestEnv kept popped (l.pos-s.base) l.header.count flag) ∧
      t.todo = .stmt (if exception popped (l.pos-s.base) (levelIndent c a.scratch (kept-1)) flag then reinsertBranch else dedentBranch) :: afterIndentTasks (marker l.header.s.base a.n) ∧
      u.todo = .stmt (RootCode.rewrite (if exception popped (l.pos-s.base) (levelIndent c a.scratch (kept-1)) flag then S4Shape.V2.RootJoint.Indentation.Pop.reinsertV else S4Shape.V2.RootJoint.Indentation.Pop.dedentV)) :: afterIndentTasksV (RootCode.marker l.header.s.base a.n) ∧
      Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧ t.state.mem=c.state.mem := by
  have sourceInputs : Inputs c (afterPopEnv kept popped (l.pos-s.base) flag) := by
    intro nv member
    simp only [afterPopEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl|rfl <;> exact ready.inputs _ (by simp [popTestEnv])
  have targetInputs : Inputs d (afterPopEnv kept popped (l.pos-s.base) flag) := by
    intro nv member
    simp only [afterPopEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl|rfl <;> exact inputsV _ (by simp [popTestEnv])
  have poppedBound : popped ≤ 5793 := by have := ready.conserved; have := ready.oldStack.2.1; omega
  let top := levelIndent c a.scratch (kept-1)
  let choice := if exception popped (l.pos-s.base) top flag then Focus.yes .here else .no .here
  obtain ⟨envF,runF⟩ := pop_routing_exec kept popped (l.pos-s.base) top flag (afterIndentTasks (marker l.header.s.base a.n))
    ready.stack.1 ready.stack.2.1 poppedBound indent64 (BitVec.isLt _)
  obtain ⟨envV,runV⟩ := routing_execV kept popped (l.pos-s.base) top flag (ChangeCode.afterIndentTasks (Stages.marker l.header.s.base a.n))
    ready.stack.1 ready.stack.2.1 poppedBound indent64 (BitVec.isLt _)
  have paramsF : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ routeProtected := by
    simp [LaserFragment.fn_935,paramNames,routeProtected,admitProtected,tabProtected]
  have paramsV : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ routeProtected := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; exact paramsF
  obtain ⟨t,pathF,tailF,frameF,callersF,effectF,agreeF⟩ := focus_read_path a c choice afterPop
    (afterIndentTasks (marker l.header.s.base a.n)) ready.ctx.current.2.1 ready.todo (agrees_of_inputs sourceInputs)
    paramsF (level_lengths_sound ready.ctx.current.1) (top_fetch_sound a c kept l.pos top ready.ctx.current.1 ready.stack rfl) runF
  obtain ⟨u,pathV,tailV,frameV,callersV,effectV,agreeV⟩ := variant_focus_read_path a d choice afterPopV
    (afterIndentTasksV (RootCode.marker l.header.s.base a.n)) liveV todoV (agrees_of_inputs targetInputs)
    paramsV (variant_level_lengths ready.ctx.current.1 pair) (variant_top_fetch ready.ctx.current.1 pair ready.stack rfl) (by
      have ran := FocusRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _)
        (S4Shape.V2.RootJoint.Indentation.focusReadRunV routeProtected levelLengths (topFetch kept top))
        (focusReadRunV routeProtected levelLengths (topFetch kept top)) (by
          intro env stmt env' run
          obtain ⟨⟨after,out⟩,ran,result⟩ := Hoare.Symbolic.bind_ok.mp run
          cases result
          unfold focusReadRunV
          rw [CoreReadRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _) S4Shape.V2.shapeRoot.locals inlineRoot.locals
            CallerDeclarations.root _ _ _ _ _ _ _ ran]
          rfl) levelLengths choice S4Shape.V2.RootJoint.Indentation.Pop.afterPopV
        (ChangeCode.afterIndentTasks (Stages.marker l.header.s.base a.n)) _ _ _ runV
      simpa only [afterPopV,afterIndentTasksV,ChangeCode.afterIndentTasks,RootCode.marker,List.map_cons,CodeContext.task] using ran)
  have ctx := ready.ctx.read_same pathF effectF (by simp [routeProtected,admitProtected,tabProtected,LexState.values])
    (by simp [carryNames,routeProtected,admitProtected,tabProtected])
  have tInputs := read_inputs effectF frameF ready.inputs (by simp [popTestEnv,routeProtected,admitProtected,tabProtected])
  have uInputs := read_inputs effectV frameV inputsV (by simp [popTestEnv,routeProtected,admitProtected,tabProtected])
  have restrict : ∀ n ∈ popProtected, n ∈ routeProtected := by simp [popProtected,routeProtected,admitProtected,tabProtected]
  have paired := paired_reads pair liveV pathF pathV ⟨effectF.1.restrict restrict,effectF.2⟩ ⟨effectV.1.restrict restrict,effectV.2⟩
    ((tInputs ("count@5214",u64 kept) (by simp [popTestEnv])).trans (uInputs ("count@5214",u64 kept) (by simp [popTestEnv])).symm)
  have memory : t.state.mem=c.state.mem := effectF.1.2.1
  have parkedCtx : LineContext a (parked a t l) l s kept depth :=
    {ctx with current := Structural.current_todo ctx.current _}
  refine ⟨t,u,pathF,pathV,⟨parkedCtx,read_stack_move effectF ready.stack,read_stack_move effectF ready.oldStack,
    read_inputs effectF frameF ready.held (by simp [indentHeld,routeProtected,admitProtected,tabProtected]),
    tInputs,ready.conserved,ready.positive,?_,?_,rfl⟩,paired,uInputs,tailF,tailV,
    read_inputs effectV frameV codesV (by simp [routeProtected,admitProtected,tabProtected]),memory⟩
  · simpa only [parked,S4Shape.V2.RootJoint.Indentation.Pop.parked,levelIndent,memory] using ready.smaller
  · simpa only [parked,S4Shape.V2.RootJoint.Indentation.Pop.parked,levelIndent,memory] using ready.finished

#print axioms route
end SInline.RootIndentation.Pop
