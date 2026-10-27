import SInline.RootPopAdmission
import SInline.CoreReadRewrite
import S4Shape.V2.RootJoint.PopBody

-- @ref LLP 0002.003#118-s4-the-route — a single count-ranked induction replays both actual pop loops and retains the source stack ledger.
namespace SInline.RootIndentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation.Pop RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

private theorem next_inputs (inputs : Inputs c (popTestEnv count popped indent saved oldFlag))
    (effect : ReadEffect popProtected c.frame c.state t.state) (frame : t.frame=c.frame)
    (updated : Inputs t [("count@5214",u64 (count-1)),("popped@7117",u64 (popped+1)),("only_attributes@7150",.bool flag)]) :
    Inputs t (popTestEnv (count-1) (popped+1) indent saved flag) := by
  intro nv member
  simp only [popTestEnv,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl|rfl|rfl|rfl|rfl
  · exact updated _ (by simp)
  · exact updated _ (by simp)
  · have one : Inputs c [("indent@6095",u64 indent)] := by
      intro nv h; have eq := List.mem_singleton.mp h; subst nv
      exact inputs _ (by simp [popTestEnv])
    exact read_inputs effect frame one (by simp [popProtected,tabProtected]) _ (by simp)
  · have one : Inputs c [("saved_count@6571",u64 saved)] := by
      intro nv h; have eq := List.mem_singleton.mp h; subst nv
      exact inputs _ (by simp [popTestEnv])
    exact read_inputs effect frame one (by simp [popProtected,tabProtected]) _ (by simp)
  · exact updated _ (by simp)

private theorem read_buffers (effect : ReadEffect popProtected c.frame c.state t.state)
    (frame : t.frame=c.frame) (buffers : RootBuffers a c) : RootBuffers a t :=
  ⟨context_of_same_bytes buffers.1 frame effect.1.2.1 effect.1.2.2.1,by simpa only [frame] using buffers.2⟩

theorem finish (a : EntryInput) (count : Nat) :
    ∀ (c d : Config) (popped indent saved paid : Nat) (flag : Bool) (previous : Option (List Nat)),
    LiveFrame LaserFragment.fn_935 c → RootBuffers a c → IndentStack a c a.scratch count paid →
    Stages.StatePair a (.afterSnapshot base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d) → LiveFrame inlineRoot d →
    Inputs c (popTestEnv count popped indent saved flag) → Inputs d (popTestEnv count popped indent saved flag) →
    count ≤ saved → saved ≤ 5793 → popped+count ≤ 5793 → indent < 2^64 →
    (previous = none ∨ ∃ old, previous = some [old] ∧ count < old) →
    ∃ t u kept finalPopped finalFlag,
      Path a {c with todo := .loopHead popPrep popCondition popAnnotation popBody previous :: c.todo} t ∧
      RootTrace a inlineRoot (rootWrites a) [] {d with todo := .loopHead prep test ann body previous :: d.todo} u ∧
      Stages.StatePair a (.afterSnapshot base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      ReadEffect popProtected c.frame c.state t.state ∧ ReadEffect popProtected d.frame d.state u.state ∧
      Inputs t (popTestEnv kept finalPopped indent saved finalFlag) ∧ Inputs u (popTestEnv kept finalPopped indent saved finalFlag) ∧
      IndentStack a t a.scratch kept paid ∧ RootBuffers a t ∧ kept ≤ count ∧ kept+finalPopped=count+popped ∧
      ¬indent < levelIndent t a.scratch (kept-1) ∧ t.todo=c.todo ∧ u.todo=d.todo := by
  induction count using Nat.strongRecOn with
  | ind count ih =>
    intro c d popped indent saved paid flag previous live buffers stack pair liveV inputsF inputsV within cap total indent64 decrease
    obtain ⟨p,q,headF,headV,paired,headReadF,headReadV,pInputs,qInputs,pTodo,qTodo⟩ :=
      admission a c d count popped indent saved paid flag previous live buffers stack pair liveV inputsF inputsV within cap indent64 decrease
    have pLive := Split.live_after (Split.live_todo live _) headF.effect
    have qLive := Split.live_after (Split.live_todo liveV _) headV.effect
    have pStack := read_stack_move headReadF stack
    have pBuffers := read_buffers headReadF headF.effect.1 buffers
    by_cases inside : indent < levelIndent c a.scratch (count-1)
    · have nonroot := no_root_pop stack inside
      let markerF := Task.loopNext popPrep popCondition popAnnotation popBody [count]
      let markerV := Task.loopNext prep test ann body [count]
      have bodyTodoF : p.todo = .stmt popBody :: markerF :: c.todo := by simpa [inside,markerF] using pTodo
      have bodyTodoV : q.todo = .stmt body :: markerV :: d.todo := by simpa [inside,markerV] using qTodo
      have bodyInputsF : Inputs p (popEnv count popped) := by
        intro nv member; simp only [popEnv,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl|rfl <;> exact pInputs _ (by simp [popTestEnv])
      have bodyInputsV : Inputs q (popEnv count popped) := by
        intro nv member; simp only [popEnv,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl|rfl <;> exact qInputs _ (by simp [popTestEnv])
      obtain ⟨r,v,bodyF,bodyV,bodyPair,bodyReadF,bodyReadV,rInputs,vInputs,shorter,rTodo,vTodo⟩ :=
        iteration a {p with todo := markerF::c.todo} {q with todo := markerV::d.todo} count popped paid
          (Split.live_todo pLive _) pBuffers pStack (AttributeStep.pair_todo paired _ _) (Split.live_todo qLive _) bodyInputsF bodyInputsV nonroot (by omega)
      have actualBodyF : Path a p r := by simpa only [Split.restore_todo bodyTodoF] using bodyF
      have actualBodyV : RootTrace a inlineRoot (rootWrites a) [] q v := by simpa only [Split.restore_todo bodyTodoV] using bodyV
      have rLive := Split.live_after pLive actualBodyF.effect
      have vLive := Split.live_after qLive actualBodyV.effect
      have nextF : step lexerS3 r = .next {r with todo := .loopHead popPrep popCondition popAnnotation popBody (some [count]) :: c.todo} := by
        have rule := step_loopNext lexerS3 {r with todo := c.todo} (prep := popPrep) (cond := popCondition) (ann := popAnnotation) (body := popBody) (rank := [count])
        simpa only [Split.restore_todo rTodo,markerF] using rule
      have nextV : step inlineProgram v = .next {v with todo := .loopHead prep test ann body (some [count]) :: d.todo} := by
        have rule := step_loopNext inlineProgram {v with todo := d.todo} (prep := prep) (cond := test) (ann := ann) (body := body) (rank := [count])
        simpa only [Split.restore_todo vTodo,markerV] using rule
      have afterReadF : ReadEffect popProtected c.frame c.state r.state :=
        headReadF.trans (by simpa only [headF.effect.1] using bodyReadF)
      have afterReadV : ReadEffect popProtected d.frame d.state v.state :=
        headReadV.trans (by simpa only [headV.effect.1] using bodyReadV)
      have nextInputsF := next_inputs pInputs bodyReadF actualBodyF.effect.1 rInputs
      have nextInputsV := next_inputs qInputs bodyReadV actualBodyV.effect.1 vInputs
      obtain ⟨t,u,kept,lastPopped,lastFlag,tailF,tailV,final,tailReadF,tailReadV,tInputs,uInputs,tStack,tBuffers,keptBound,conserved,finished,tTodo,uTodo⟩ :=
        ih (count-1) (by omega) {r with todo := c.todo} {v with todo := d.todo} (popped+1) indent saved paid
          (levelAttribute a p (count-1)) (some [count]) (Split.live_todo rLive _)
          (read_buffers afterReadF (actualBodyF.effect.1.trans headF.effect.1) buffers) shorter
          (AttributeStep.pair_todo bodyPair _ _) (Split.live_todo vLive _) nextInputsF nextInputsV (by omega) cap (by omega) indent64 (Or.inr ⟨count,rfl,by omega⟩)
      refine ⟨t,u,kept,lastPopped,lastFlag,
        headF.trans (actualBodyF.trans ((Split.Path.todoStep a rLive nextF).trans tailF)),
        headV.trans (actualBodyV.trans ((RootTrace.todoStep a vLive nextV).trans tailV)),final,
        afterReadF.trans ?_,afterReadV.trans ?_,tInputs,uInputs,tStack,tBuffers,by omega,by omega,finished,tTodo,uTodo⟩
      · simpa only [actualBodyF.effect.1,headF.effect.1] using tailReadF
      · simpa only [actualBodyV.effect.1,headV.effect.1] using tailReadV
    · have levels : levelIndent p a.scratch = levelIndent c a.scratch := by
        funext i
        have memory : p.state.mem=c.state.mem := headReadF.1.2.1
        simp only [levelIndent,memory]
      exact ⟨p,q,count,popped,flag,headF,headV,paired,headReadF,headReadV,pInputs,qInputs,pStack,pBuffers,
        Nat.le_refl _,rfl,by rw [levels]; exact inside,by simpa [inside] using pTodo,by simpa [inside] using qTodo⟩

theorem replay (a : EntryInput) (c d : Config) (count popped indent saved paid : Nat) (flag : Bool)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (stack : IndentStack a c a.scratch count paid) (pair : Stages.StatePair a (.afterSnapshot base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (inputsF : Inputs c (popTestEnv count popped indent saved flag))
    (inputsV : Inputs d (popTestEnv count popped indent saved flag))
    (within : count ≤ saved) (cap : saved ≤ 5793) (total : popped+count ≤ 5793) (indent64 : indent < 2^64) :
    ∃ t u kept finalPopped finalFlag,
      Path a {c with todo := .stmt popLoop :: c.todo} t ∧
      RootTrace a inlineRoot (rootWrites a) [] {d with todo := .stmt loop :: d.todo} u ∧
      Stages.StatePair a (.afterSnapshot base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      ReadEffect popProtected c.frame c.state t.state ∧ ReadEffect popProtected d.frame d.state u.state ∧
      Inputs t (popTestEnv kept finalPopped indent saved finalFlag) ∧ Inputs u (popTestEnv kept finalPopped indent saved finalFlag) ∧
      IndentStack a t a.scratch kept paid ∧ RootBuffers a t ∧ kept ≤ count ∧ kept+finalPopped=count+popped ∧
      ¬indent < levelIndent t a.scratch (kept-1) ∧ t.todo=c.todo ∧ u.todo=d.todo := by
  obtain ⟨t,u,kept,lastPopped,lastFlag,pathF,pathV,paired,readF,readV,tInputs,uInputs,stack,buffers,within,conserved,finished,tTodo,uTodo⟩ :=
    finish a count c d popped indent saved paid flag none live buffers stack pair liveV inputsF inputsV within cap total indent64 (Or.inl rfl)
  have firstF : step lexerS3 {c with todo := .stmt popLoop :: c.todo} =
      .next {c with todo := .loopHead popPrep popCondition popAnnotation popBody none :: c.todo} := by
    rw [pop_loop_shape]; rfl
  have firstV : step inlineProgram {d with todo := .stmt loop :: d.todo} =
      .next {d with todo := .loopHead prep test ann body none :: d.todo} := by
    rw [loop,loop_shape]; rfl
  exact ⟨t,u,kept,lastPopped,lastFlag,
    (Split.Path.todoStep a (Split.live_todo live _) firstF).trans pathF,
    (RootTrace.todoStep a (Split.live_todo liveV _) firstV).trans pathV,
    paired,readF,readV,tInputs,uInputs,stack,buffers,within,conserved,finished,tTodo,uTodo⟩

#print axioms replay

#print axioms finish
end SInline.RootIndentation.Pop
