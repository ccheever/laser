import Validator.Showcase.LexerCore.ScanQuotedColor.Front
import Validator.Showcase.LexerCore.ScanQuotedColor.RoutingCode
import Validator.Showcase.LexerCore.ScanQuotedColor.Transport

/-!
[inferred] Administrative and scalar path combinators retain the real frozen continuation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked route selection.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {start : Nat}

 theorem scalar_kept (a : EntryInput) (c : Config) (stmt : Stmt)
    (initial current : LexState) (start finish cursor available : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (input : Inputs c env)
    (run : Symbolic.exec LaserFragment.fn_934.locals routeKeep Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Checked lexerS3 a stmt c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      LocalEffect c.frame routeKeep c.state t.state ∧ Symbolic.Agrees t.frame t.state env' := by
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.exec_sound lexerS3 a stmt c live.shape live.distinct
    (agrees_of_inputs input) (Symbolic.noLengths_sound c.frame c.state) run
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have inv' := invariant_of_local inv frame (effect.restrict (by
    intro name hn; exact List.mem_append_left _ hn))
  have eff := effect_of_local live frame callers (effect.restrict (by
    intro name hn; rw [scan_readonly] at hn
    exact List.mem_append_left _ (List.mem_append_left _ hn)))
  exact ⟨t,checked,live.local frame callers effect,inv',eff,effect,agree⟩

theorem checked_path (checked : Checked lexerS3 a stmt c exit values t)
    (effect : Effect LaserFragment.fn_934 c t (fun _ => False) mutable)
    (subset : ∀ name ∈ mutable, name ∈ scanMutable) :
    Path a initial start finish {c with todo := .stmt stmt :: c.todo} t := by
  exact ⟨checked.count,checked.segment.path,checked.safe,checked.immutable,
    ((effect.weaken (fun _ h => False.elim h)).allow_mutable subset)⟩

theorem seq_path (live : LiveFrame LaserFragment.fn_934 c)
    (todo : c.todo = .stmt (.seq l r) :: rest) :
    Path a initial start finish c {c with todo := .stmt l :: .stmt r :: rest} := by
  apply Split.Path.todoStep a live
  simp only [step,perform,todo,performStmt]
  rfl

theorem enter_test (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (input : Inputs c env)
    (run : Symbolic.exec LaserFragment.fn_934.locals routeKeep Symbolic.noLengths env prepCode = .ok (env',none))
    (test : Symbolic.eval env' Symbolic.noLengths conditionCode = .ok (.bool flag))
    (todo : c.todo = .stmt (.ite prepCode conditionCode yesCode noCode) :: rest) :
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      LocalEffect c.frame routeKeep c.state t.state ∧
      Symbolic.Agrees t.frame t.state env' ∧
      t.todo = .stmt (if flag then yesCode else noCode) :: rest := by
  let d := {c with todo := .branch conditionCode yesCode noCode :: rest}
  obtain ⟨t,checked,liveT,invT,effect,localEffect,agree⟩ :=
    scalar_kept a d prepCode initial current start finish cursor available (Split.live_todo live _) inv input run
  have opening : step lexerS3 c = .next {d with todo := .stmt prepCode :: d.todo} := by
    simp only [step,perform,todo,performStmt]
    rfl
  have startPath : Path a initial start finish c {d with todo := .stmt prepCode :: d.todo} :=
    Split.Path.todoStep a live opening
  have bodyPath := checked_path (initial := initial) (start := start) (finish := finish) checked effect (by simp)
  have tTodo : t.todo = d.todo := by cases checked.segment <;> assumption
  have test' : evalBool t.frame t.state conditionCode = .ok flag := by
    unfold evalBool
    rw [Symbolic.eval_sound agree (Symbolic.noLengths_sound _ _) conditionCode (.bool flag) test]
    rfl
  let u := {t with todo := .stmt (if flag then yesCode else noCode) :: rest}
  have branch : step lexerS3 t = .next u := by
    simp only [step,perform,tTodo,d,test']
    rfl
  have last : Path a initial start finish t u := Split.Path.todoStep a liveT branch
  refine ⟨u,startPath.trans (bodyPath.trans last),Split.live_todo liveT _,invT,?_,localEffect,agree,rfl⟩
  exact effect

#print axioms enter_test
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
