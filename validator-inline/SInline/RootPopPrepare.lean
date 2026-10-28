import SInline.RootPopSetup

-- @ref LLP 0002.003#118-s4-the-route — compose changed-line admission and the complete joint pop loop before the post-pop continuation.
namespace SInline.RootIndentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem prepare (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (depth : Nat)
    (ready : SnapshotReady a c l s depth) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (zeroV : d.frame.read d.state "refusal@6753" = .ok (u32 0))
    (todoV : d.todo = .stmt RootSnapshotCode.afterSnapshot :: RootCode.marker l.header.s.base a.n)
    (flat : s.depth=0) (tab : l.tab=false)
    (smaller : l.pos-s.base < levelIndent c a.scratch (l.header.count-1)) :
    ∃ t u kept popped flag, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
      PoppedReady a t l s depth kept popped flag ∧ Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      Inputs u (popTestEnv kept popped (l.pos-s.base) l.header.count flag) ∧
      u.todo = .stmt afterPopV :: afterIndentTasksV (RootCode.marker l.header.s.base a.n) ∧
      Inputs t [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧
      Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
  obtain ⟨p,q,admittedF,admittedV,pair1,ctx1,stack1,agreeF,agreeV,tailF1,tailV1,mem1⟩ :=
    changed_admission_pair false a c d l s depth ready pair liveV zeroV todoV flat tab smaller
  obtain ⟨r,v,setupF,setupV,pair2,ctx2,stack2,inputsF,inputsV,held2,tailF2,tailV2,mem2,codesF,codesV⟩ :=
    setup a p q l s depth (levelIndent c a.scratch (l.header.count-1)) ctx1 stack1 pair1 (Split.live_after liveV admittedV.effect) agreeF agreeV tailF1 tailV1
  let restF := .stmt afterPop :: afterIndentTasks (marker l.header.s.base a.n)
  let restV := .stmt afterPopV :: afterIndentTasksV (RootCode.marker l.header.s.base a.n)
  obtain ⟨t,u,kept,popped,flag,loopF,loopV,pair3,readF,readV,tInputs,uInputs,tStack,tBuffers,keptBound,conserved,finished,tTodo,uTodo⟩ :=
    replay a {r with todo := restF} {v with todo := restV} l.header.count 0 (l.pos-s.base) l.header.count s.base false
      (Split.live_todo ctx2.current.2.1 _) ctx2.current.1 stack2 (AttributeStep.pair_todo pair2 _ _) (Split.live_todo (Split.live_after (Split.live_after liveV admittedV.effect) setupV.effect) _) inputsF inputsV
      (Nat.le_refl _) stack2.2.1 (by have := stack2.2.1; omega) (changed_indent_bound ready)
  have actualF : Path a r t := by simpa only [restF,Split.restore_todo tailF2] using loopF
  have actualV : RootTrace a inlineRoot (rootWrites a) [] v u := by simpa only [restV,Split.restore_todo tailV2] using loopV
  have stateInputs := read_inputs readF actualF.effect.1 ctx2.current.2.2.2.2.1.append.1
    (by simp [popProtected,tabProtected,LexState.values])
  have countInput : Inputs t [("count@5214",u64 kept)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    exact tInputs _ (by simp [popTestEnv])
  have ctx3 := ctx2.read_move actualF readF ctx2.current.2.2.2.1 (stateInputs.join countInput) rfl rfl rfl rfl rfl
    (by simp [carryNames,popProtected,tabProtected])
  have oldStack := read_stack_move readF stack2
  have held := read_inputs readF actualF.effect.1 held2 (by simp [indentHeld,popProtected,tabProtected])
  have mem3 : t.state.mem=r.state.mem := readF.1.2.1
  have smaller3 : l.pos-s.base < levelIndent t a.scratch (l.header.count-1) := by
    simpa only [levelIndent,mem3,mem2,mem1] using smaller
  have conserved : kept+popped=l.header.count := by omega
  have positive : 1 ≤ popped := by
    by_cases zero : popped=0
    · have same : kept=l.header.count := by omega
      rw [same] at finished
      exact False.elim (finished smaller3)
    · omega
  have basePos : s.base ≤ l.pos := by rw [ctx2.base]; exact ctx2.facts.2.2.1
  have posBound : l.pos ≤ a.n := by
    have := ctx2.facts.2.2.2.1; have := ctx2.facts.2.2.2.2.1; have := ctx2.facts.2.2.2.2.2.1; omega
  exact ⟨t,u,kept,popped,flag,admittedF.trans (setupF.trans actualF),admittedV.trans (setupV.trans actualV),
    ⟨ctx3,stack_paid tStack basePos posBound,oldStack,held,tInputs,conserved,positive,smaller3,finished,tTodo⟩,
    pair3,uInputs,uTodo,
    read_inputs readF actualF.effect.1 codesF (by simp [popProtected,tabProtected]),
    read_inputs readV actualV.effect.1 codesV (by simp [popProtected,tabProtected])⟩

#print axioms prepare
end SInline.RootIndentation.Pop
