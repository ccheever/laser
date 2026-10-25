import Validator.Showcase.LexerCore.RootIndentScan.PopHeader
import Validator.Showcase.LexerCore.RootIndentScan.PopStep

/-!
[inferred] Count is the finite pop-loop rank. Every recursive iteration checks
its frozen header, reads initialized fields, and proves the actual back edge.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — finite checked indentation popping.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

private theorem read_stack (effect : ReadEffect readonly c.frame c.state t.state)
    (stack : IndentStack a c addr count paid) : IndentStack a t addr count paid := by
  have memory : t.state.mem = c.state.mem := effect.1.2.1
  have initialized : t.state.initialized = c.state.initialized := effect.1.2.2.1
  have values : levelIndent t addr = levelIndent c addr := by funext i; simp only [levelIndent,memory]
  simpa only [IndentStack,values,levelIndent,LevelPrefix,Initialized,memory,initialized] using stack

private theorem read_buffers (effect : ReadEffect readonly c.frame c.state t.state)
    (frame : t.frame = c.frame) (buffers : RootBuffers a c) : RootBuffers a t :=
  ⟨context_of_same_bytes buffers.1 frame effect.1.2.1 effect.1.2.2.1,
    by simpa only [frame] using buffers.2⟩

 theorem pop_loop_path (a : EntryInput) (count : Nat) :
    ∀ (c : Config) (rest : List Task) (popped indent saved paid : Nat) (flag : Bool)
      (previous : Option (List Nat)),
    LiveFrame LaserFragment.fn_935 c → RootBuffers a c → IndentStack a c a.scratch count paid →
    Inputs c (popTestEnv count popped indent saved flag) → count ≤ saved → saved ≤ 5793 →
    popped+count ≤ 5793 → indent < 2^64 →
    (previous = none ∨ ∃ old, previous = some [old] ∧ count < old) →
    c.todo = .loopHead popPrep popCondition popAnnotation popBody previous :: rest →
    ∃ t kept finalPopped finalFlag, Path a c t ∧ t.todo = rest ∧
      ReadEffect popProtected c.frame c.state t.state ∧
      Inputs t (popTestEnv kept finalPopped indent saved finalFlag) ∧
      IndentStack a t a.scratch kept paid ∧ RootBuffers a t ∧
      kept ≤ count ∧ kept+finalPopped = count+popped ∧
      ¬ indent < levelIndent t a.scratch (kept-1) := by
  induction count using Nat.strongRecOn with
  | ind count ih =>
    intro c rest popped indent saved paid flag previous live buffers stack inputs within savedBound total indent64 decrease todo
    obtain ⟨prepared,headerPath,preparedTodo,preparedFrame,preparedCallers,preparedEffect,preparedInputs,condition⟩ :=
      pop_header_prepare a c rest count popped indent saved paid flag previous live buffers stack inputs within savedBound indent64 todo
    have preparedLive := Split.live_after live headerPath.effect
    have preparedStack : IndentStack a prepared a.scratch count paid := read_stack preparedEffect stack
    have preparedBuffers : RootBuffers a prepared := read_buffers preparedEffect preparedFrame buffers
    have headerInputs : Inputs prepared (popTestEnv count popped indent saved flag) := by
      intro nv member
      exact preparedInputs nv (by simp only [popPreparedEnv,List.mem_append]; exact Or.inr member)
    have preparedLevels : levelIndent prepared a.scratch = levelIndent c a.scratch := by
      funext i
      have memory : prepared.state.mem = c.state.mem := preparedEffect.1.2.1
      simp only [levelIndent,memory]
    by_cases popping : indent < levelIndent c a.scratch (count-1)
    · have nonroot := no_root_pop stack popping
      have test : evalBool prepared.frame prepared.state popCondition = .ok true := by simpa only [popping,decide_true] using condition
      let testBase := {prepared with todo := rest}
      let bodyStart := {prepared with todo := .stmt popBody :: .loopNext popPrep popCondition popAnnotation popBody [count] :: rest}
      have countInput : prepared.frame.read prepared.state "count@5214" = .ok (u64 count) :=
        headerInputs ("count@5214",u64 count) (by simp [popTestEnv])
      have stepTest : step lexerS3 prepared = .next bodyStart := by
        have rule := step_loopTest_true (prep := popPrep) (cond := popCondition) (ann := popAnnotation)
          (body := popBody) (previous := previous) lexerS3 testBase count test
          (pop_iteration_checks testBase) (pop_rank_checks testBase)
          (by rw [pop_annotation_shape]; rfl) (pop_rank_sign testBase (Split.live_todo preparedLive _))
          (pop_rank_value testBase count countInput) (by omega) decrease
        simpa only [testBase,Split.restore_todo preparedTodo] using rule
      have testPath : Path a prepared bodyStart := Split.Path.todoStep a preparedLive stepTest
      have bodyInputs : Inputs bodyStart (popEnv count popped) := by
        intro nv member
        simp only [popEnv,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl
        · exact headerInputs ("count@5214",u64 count) (by simp [popTestEnv])
        · exact headerInputs ("popped@7117",u64 popped) (by simp [popTestEnv])
      obtain ⟨bodyEnd,bodyPath,bodyTodo,bodyFrame,bodyCallers,bodyEffect,updated,shorter⟩ := pop_iteration a bodyStart
        (.loopNext popPrep popCondition popAnnotation popBody [count] :: rest) count popped paid
        (Split.live_todo preparedLive _) preparedBuffers preparedStack rfl bodyInputs nonroot (by omega)
      have bodyLive := Split.live_after preparedLive (testPath.trans bodyPath).effect
      let next := {bodyEnd with todo := .loopHead popPrep popCondition popAnnotation popBody (some [count]) :: rest}
      have stepNext : step lexerS3 bodyEnd = .next next := by
        have rule := step_loopNext (prep := popPrep) (cond := popCondition) (ann := popAnnotation)
          (body := popBody) (rank := [count]) lexerS3 {bodyEnd with todo := rest}
        simpa only [Split.restore_todo bodyTodo] using rule
      have backPath : Path a bodyEnd next := Split.Path.todoStep a bodyLive stepNext
      have nextFrame : next.frame = c.frame := bodyFrame.trans preparedFrame
      have afterRead : ReadEffect popProtected c.frame c.state next.state :=
        preparedEffect.trans (by simpa only [bodyStart,preparedFrame] using bodyEffect)
      have nextBuffers : RootBuffers a next := read_buffers afterRead nextFrame buffers
      have nextInputs : Inputs next (popTestEnv (count-1) (popped+1) indent saved
          (levelAttribute a bodyStart (count-1))) := by
        intro nv member
        simp only [popTestEnv,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl | rfl | rfl
        · exact updated ("count@5214",u64 (count-1)) (by simp)
        · exact updated ("popped@7117",u64 (popped+1)) (by simp)
        · exact read_inputs bodyEffect bodyFrame
            (show Inputs bodyStart [("indent@6095",u64 indent)] from by
              intro nv h; simp only [List.mem_singleton] at h; subst nv
              exact headerInputs ("indent@6095",u64 indent) (by simp [popTestEnv]))
            (by simp [popProtected,tabProtected]) _ (by simp)
        · exact read_inputs bodyEffect bodyFrame
            (show Inputs bodyStart [("saved_count@6571",u64 saved)] from by
              intro nv h; simp only [List.mem_singleton] at h; subst nv
              exact headerInputs ("saved_count@6571",u64 saved) (by simp [popTestEnv]))
            (by simp [popProtected,tabProtected]) _ (by simp)
        · exact updated ("only_attributes@7150",.bool (levelAttribute a bodyStart (count-1))) (by simp)
      obtain ⟨t,kept,finalPopped,finalFlag,tailPath,tailTodo,tailRead,tailInputs,tailStack,tailBuffers,keptBound,conserved,finished⟩ :=
        ih (count-1) (by omega) next rest (popped+1) indent saved paid
          (levelAttribute a bodyStart (count-1)) (some [count])
          (Split.live_todo bodyLive _) nextBuffers shorter nextInputs (by omega) savedBound
          (by omega) indent64 (Or.inr ⟨count,rfl,by omega⟩) rfl
      have totalPath := headerPath.trans (testPath.trans (bodyPath.trans (backPath.trans tailPath)))
      have totalRead : ReadEffect popProtected c.frame c.state t.state :=
        afterRead.trans (by simpa only [nextFrame] using tailRead)
      exact ⟨t,kept,finalPopped,finalFlag,totalPath,tailTodo,totalRead,tailInputs,tailStack,tailBuffers,
        by omega,by omega,finished⟩
    · have test : evalBool prepared.frame prepared.state popCondition = .ok false := by simpa only [popping,decide_false] using condition
      let final := {prepared with todo := rest}
      have stepTest : step lexerS3 prepared = .next final := by
        have rule := step_loopTest_false (prep := popPrep) (cond := popCondition) (ann := popAnnotation)
          (body := popBody) (previous := previous) lexerS3 {prepared with todo := rest} test
        simpa only [Split.restore_todo preparedTodo] using rule
      have exitPath : Path a prepared final := Split.Path.todoStep a preparedLive stepTest
      refine ⟨final,count,popped,flag,headerPath.trans exitPath,rfl,preparedEffect,headerInputs,preparedStack,
        preparedBuffers,Nat.le_refl _,rfl,?_⟩
      change ¬ indent < levelIndent prepared a.scratch (count-1)
      rw [preparedLevels]
      exact popping

 theorem pop_loop_checked (a : EntryInput) (c : Config) (count popped indent saved paid : Nat) (flag : Bool)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (stack : IndentStack a c a.scratch count paid) (inputs : Inputs c (popTestEnv count popped indent saved flag))
    (within : count ≤ saved) (savedBound : saved ≤ 5793) (total : popped+count ≤ 5793)
    (indent64 : indent < 2^64) :
    ∃ t kept finalPopped finalFlag, Checked lexerS3 a popLoop c .normal [] t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧ ReadEffect popProtected c.frame c.state t.state ∧
      Inputs t (popTestEnv kept finalPopped indent saved finalFlag) ∧
      IndentStack a t a.scratch kept paid ∧ RootBuffers a t ∧
      kept ≤ count ∧ kept+finalPopped = count+popped ∧
      ¬ indent < levelIndent t a.scratch (kept-1) := by
  let start := {c with todo := .loopHead popPrep popCondition popAnnotation popBody none :: c.todo}
  obtain ⟨t,kept,finalPopped,finalFlag,path,todo,effect,afterInputs,afterStack,afterBuffers,keptBound,conserved,finished⟩ :=
    pop_loop_path a count start c.todo popped indent saved paid flag none (Split.live_todo live _)
      buffers stack inputs within savedBound total indent64 (Or.inl rfl) rfl
  have frame : t.frame = c.frame := path.effect.1
  have callers : t.callers = c.callers := path.effect.2.1
  have readPath : ReadPath lexerS3 a popProtected start t :=
    ⟨path.count,path.steps,path.safe,path.immutable,frame,callers,effect⟩
  have checked : Checked lexerS3 a (.while popPrep popCondition popAnnotation popBody) c .normal [] t :=
    checked_while_from_path lexerS3 a c popCondition readPath todo
  refine ⟨t,kept,finalPopped,finalFlag,?_,frame,callers,effect,afterInputs,afterStack,afterBuffers,
    keptBound,conserved,finished⟩
  simpa only [pop_loop_shape] using checked

#print axioms pop_loop_checked

#print axioms pop_loop_path
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
