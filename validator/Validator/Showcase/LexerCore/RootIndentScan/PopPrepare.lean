import Validator.Showcase.LexerCore.RootIndentScan.AdmissionReady
import Validator.Showcase.LexerCore.RootIndentScan.DedentBody
import Validator.Showcase.LexerCore.RootIndentScan.PopLoop

/-!
[inferred] Compose flat non-tab admission, pop initialization and the already
proved frozen pop loop. Its result retains the original stack for reinsertion.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain old-stack charge while popping without writes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
set_option linter.unusedSimpArgs false

def popSetupProtected : List Name := admitProtected ++ ["bad_col@6782"]
def popInitialEnv (count indent : Nat) : Env :=
  [("count@5214",u64 count),("saved_count@6571",u64 count),("indent@6095",u64 indent)]

theorem pop_setup_exec (count indent : Nat) (rest : List Task) :
    focusRun (focusReadRun popSetupProtected levelLengths (fun _ _ _ => .error "no reads")) levelLengths
      popSetupRoute popBranch rest (popInitialEnv count indent,()) =
      .ok (([("only_attributes@7150",.bool false),("$initializer207",.bool false),
        ("popped@7117",u64 0),("$initializer206",u64 0)] ++ popInitialEnv count indent,()),
        .stmt popLoop :: .stmt afterPop :: rest) := by
  simp (maxSteps := 1000000) [focusRun,focusReadRun,popSetupRoute,popBranch,popConditional,pushConditional,
    tabConditional,flatConditional,admission,indentationAndSeen,afterSnapshot,lineTail,body,outer,left,right,
    trueArm,falseArm,execWith,readAtom,Symbolic.eval,Symbolic.read,popInitialEnv,popSetupProtected,
    admitProtected,tabProtected,LaserFragment.fn_935,LaserFragment.stmt_935_0,Ty.accepts,Width.bits,
    BEq.beq,instBEqWidth.beq,Option.toExcept,u64,Bind.bind,Except.bind,Pure.pure,Except.pure,
    popLoop,popRest,afterPop,popPrep,popCondition,popAnnotation,popBody] <;> rfl

structure PoppedReady (a : EntryInput) (c : Config) (l : Line) (s : LexState)
    (savedDepth kept popped : Nat) (flag : Bool) : Prop where
  ctx : LineContext a c l s kept savedDepth
  stack : IndentStack a c a.scratch kept l.pos
  oldStack : IndentStack a c a.scratch l.header.count s.base
  held : Inputs c (indentHeld (l.pos-s.base))
  inputs : Inputs c (popTestEnv kept popped (l.pos-s.base) l.header.count flag)
  conserved : kept+popped = l.header.count
  positive : 1 ≤ popped
  smaller : l.pos-s.base < levelIndent c a.scratch (l.header.count-1)
  finished : ¬ l.pos-s.base < levelIndent c a.scratch (kept-1)
  todo : c.todo = .stmt afterPop :: afterIndentTasks (marker l.header.s.base a.n)

theorem pop_prepare (a : EntryInput) (c : Config) (l : Line) (s : LexState) (savedDepth : Nat)
    (ready : SnapshotReady a c l s savedDepth) (flat : s.depth = 0) (tab : l.tab = false)
    (smaller : l.pos-s.base < levelIndent c a.scratch (l.header.count-1)) :
    ∃ t kept popped flag, Path a c t ∧ PoppedReady a t l s savedDepth kept popped flag := by
  have ctx := context_of_ready ready
  have oldStack := ready.2.2.2.2.2.2.2.1
  have protectedNames : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ admitProtected := by
    simp [LaserFragment.fn_935,paramNames,admitProtected,tabProtected]
  obtain ⟨admitted,p1,todo1,frame1,callers1,effect1,agree1⟩ := focus_read_path a c popRoute
    afterSnapshot (marker l.header.s.base a.n) ctx.current.2.1 ready.2.2.2.2.2.2.2.2.2.2.2
    (agrees_of_inputs (changed_admission_inputs ready tab)) protectedNames (level_lengths_sound ctx.current.1)
    (top_fetch_sound a c l.header.count s.base (levelIndent c a.scratch (l.header.count-1)) ctx.current.1 oldStack rfl)
    (pop_admission_exec s l.header.count (l.pos-s.base) (levelIndent c a.scratch (l.header.count-1))
      l.finish l.pos (marker l.header.s.base a.n) flat oldStack.1 oldStack.2.1 (changed_indent_bound ready) (BitVec.isLt _) smaller)
  have ctx1 := changed_read_context ready p1 effect1
  have stack1 := read_stack_move effect1 oldStack
  have held1 : Inputs admitted (indentHeld (l.pos-s.base)) := by
    apply inputs_of_agrees agree1
    simp [indentHeld,popAdmittedEnv,pushAdmittedEnv,equalEnv,nestedEnv,Symbolic.read,Option.toExcept]
  have setupInputs : Inputs admitted (popInitialEnv l.header.count (l.pos-s.base)) := by
    intro nv member
    simp only [popInitialEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl
    · exact ctx1.current.2.2.2.2.1 _ (by simp)
    · exact ctx1.saved.2.2 _ (by simp)
    · exact held1 _ (by simp [indentHeld])
  obtain ⟨prepared,p2,todo2,frame2,callers2,effect2,agree2⟩ := focus_read_path a admitted popSetupRoute popBranch
    (afterIndentTasks (marker l.header.s.base a.n)) ctx1.current.2.1 todo1 (agrees_of_inputs setupInputs)
    (by simp [LaserFragment.fn_935,paramNames,popSetupProtected,admitProtected,tabProtected])
    (level_lengths_sound ctx1.current.1) (by intro state name idx field i value check mem initialized evaluated fetched; contradiction)
    (pop_setup_exec l.header.count (l.pos-s.base) (afterIndentTasks (marker l.header.s.base a.n)))
  have ctx2 := ctx1.read_same p2 effect2 (by simp [popSetupProtected,admitProtected,tabProtected,LexState.values])
    (by simp [carryNames,popSetupProtected,admitProtected,tabProtected])
  have stack2 := read_stack_move effect2 stack1
  have held2 := read_inputs effect2 frame2 held1 (by simp [indentHeld,popSetupProtected,admitProtected,tabProtected])
  have loopInputs : Inputs prepared (popTestEnv l.header.count 0 (l.pos-s.base) l.header.count false) := by
    apply inputs_of_agrees agree2
    simp [popTestEnv,popInitialEnv,Symbolic.read,Option.toExcept]
  let rest := .stmt afterPop :: afterIndentTasks (marker l.header.s.base a.n)
  let base := {prepared with todo := rest}
  obtain ⟨t,kept,popped,flag,checked,frame3,callers3,effect3,inputs3,stack3,buffers3,keptBound,conserved,finished⟩ :=
    pop_loop_checked a base l.header.count 0 (l.pos-s.base) l.header.count s.base false
      (Split.live_todo ctx2.current.2.1 _) ctx2.current.1 stack2 loopInputs (Nat.le_refl _) stack2.2.1
      (by have := stack2.2.1; omega) (changed_indent_bound ready)
  have actualEffect : ReadEffect popProtected prepared.frame prepared.state t.state := effect3
  have effect := effect_of_read ctx2.current.2.1 frame3 callers3
    ⟨actualEffect.1.restrict (by simp [LaserFragment.fn_935,paramNames,popProtected,tabProtected]),actualEffect.2⟩
  have p3 := checked_path a prepared t popLoop rest todo2 checked (effect.weaken (fun _ h => False.elim h))
  have stateInputs := read_inputs actualEffect frame3 ctx2.current.2.2.2.2.1.append.1
    (by simp [popProtected,tabProtected,LexState.values])
  have countInput : Inputs t [("count@5214",u64 kept)] := by
    intro nv member; simp only [List.mem_singleton] at member; subst nv
    exact inputs3 _ (by simp [popTestEnv])
  have ctx3 := ctx2.read_move p3 actualEffect ctx2.current.2.2.2.1 (stateInputs.join countInput) rfl rfl rfl rfl rfl
    (by simp [carryNames,popProtected,tabProtected])
  have oldStack3 := read_stack_move actualEffect stack2
  have held3 := read_inputs actualEffect frame3 held2 (by simp [indentHeld,popProtected,tabProtected])
  have mem1 : admitted.state.mem = c.state.mem := effect1.1.2.1
  have mem2 : prepared.state.mem = admitted.state.mem := effect2.1.2.1
  have mem3 : t.state.mem = prepared.state.mem := actualEffect.1.2.1
  have smaller3 : l.pos-s.base < levelIndent t a.scratch (l.header.count-1) := by
    simpa only [levelIndent,mem3,mem2,mem1] using smaller
  have total : kept+popped = l.header.count := by omega
  have positive : 1 ≤ popped := by
    by_cases zero : popped = 0
    · have same : kept = l.header.count := by omega
      rw [same] at finished
      exact False.elim (finished smaller3)
    · omega
  have basePos : s.base ≤ l.pos := by rw [ctx.base]; exact ctx.facts.2.2.1
  have posBound : l.pos ≤ a.n := by
    have := ctx.facts.2.2.2.1; have := ctx.facts.2.2.2.2.1; have := ctx.facts.2.2.2.2.2.1; omega
  have afterTodo : t.todo = rest := by cases checked.segment; assumption
  exact ⟨t,kept,popped,flag,p1.trans (p2.trans p3),ctx3,stack_paid stack3 basePos posBound,
    oldStack3,held3,inputs3,total,positive,smaller3,finished,afterTodo⟩

#print axioms pop_prepare
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
