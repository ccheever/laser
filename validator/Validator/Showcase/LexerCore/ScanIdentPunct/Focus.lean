import Validator.Showcase.LexerCore.ScanIdentPunct.Scalar

/-!
[inferred] A scalar spine stops at its real rightmost continuation. It preserves
protected route locals while supplying a complete finite caller path.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose exact scalar continuations.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

theorem pure_path (a : EntryInput) (readonly : List Name)
    (protects : ∀ n ∈ keep, n ∈ readonly) (c : Config) (initial : LexState)
    (start finish : Nat) (stmt : Stmt) (rest : List Task) (env env' : Symbolic.Env)
    (live : LiveFrame LaserFragment.fn_934 c) (agree : Symbolic.Agrees c.frame c.state env)
    (todo : c.todo = .stmt stmt :: rest)
    (executed : Symbolic.exec LaserFragment.fn_934.locals readonly Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      t.frame = c.frame ∧ LocalEffect c.frame readonly c.state t.state ∧
      Symbolic.Agrees t.frame t.state env' ∧ t.todo = rest := by
  let base := { c with todo := rest }
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.exec_sound lexerS3 a stmt base live.shape live.distinct
    agree (Symbolic.noLengths_sound c.frame c.state) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have tTodo : t.todo = rest := by cases checked.segment <;> assumption

  refine ⟨t,⟨checked.count,?_,?_,checked.immutable,(by
      exact ((show Effect LaserFragment.fn_934 c t (fun _ => False) scanMutable from effect_of_local_except live frame callers (effect.restrict protects) (by
        intro name param fixed
        rw [scan_readonly] at param
        simp only [scanReadonly,List.mem_cons,List.not_mem_nil,or_false] at param
        rcases param with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
          simp_all [scanMutable,keep,scanReadonly]))).weaken (fun _ impossible => False.elim impossible))⟩,
    live.local frame callers effect,frame,effect,agree,tTodo⟩
  · have h := checked.segment.path
    change Steps lexerS3 checked.count { c with todo := .stmt stmt :: rest } t at h
    rwa [Split.restore_todo todo] at h
  · have h := checked.safe
    change AccessSafe lexerS3 a checked.count { c with todo := .stmt stmt :: rest } at h
    rwa [Split.restore_todo todo] at h

theorem seq_path (a : EntryInput) (c : Config) (initial : LexState)
    (start finish : Nat) (left right : Stmt) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (todo : c.todo = .stmt (.seq left right) :: rest) :
    Path a initial start finish c { c with todo := .stmt left :: .stmt right :: rest } := by
  apply Split.Path.todoStep a live
  have h := step_seq lexerS3 { c with todo := rest } left right
  simpa only [Split.restore_todo todo] using h

/-- A scalar prefix whose rightmost continuation is the real pending call. -/
inductive Spine : Stmt → Stmt → Stmt → Prop where
  | last (head tail : Stmt) : Spine head tail (.seq head tail)
  | seq (head : Stmt) : Spine codePrefix tail whole → Spine (.seq head codePrefix) tail (.seq head whole)

theorem spine_path (a : EntryInput) (readonly : List Name)
    (protects : ∀ n ∈ keep, n ∈ readonly) (initial : LexState) (start finish : Nat)
    (spine : Spine codePrefix tail whole) :
    ∀ (c : Config) (rest : List Task) (env env' : Symbolic.Env),
    LiveFrame LaserFragment.fn_934 c → Symbolic.Agrees c.frame c.state env →
    c.todo = .stmt whole :: rest →
    Symbolic.exec LaserFragment.fn_934.locals readonly Symbolic.noLengths env codePrefix = .ok (env',none) →
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      t.frame = c.frame ∧ LocalEffect c.frame readonly c.state t.state ∧
      Symbolic.Agrees t.frame t.state env' ∧ t.todo = .stmt tail :: rest := by
  induction spine with
  | last head tail =>
    intro c rest env env' live agree todo executed
    have admin := seq_path a c initial start finish head tail rest live todo
    let d := { c with todo := .stmt head :: .stmt tail :: rest }
    obtain ⟨t,path,tLive,frame,effect,tAgree,tTodo⟩ :=
      pure_path a readonly protects d initial start finish head (.stmt tail::rest) env env'
        (Split.live_todo live _) agree rfl executed
    exact ⟨t,admin.trans path,tLive,frame,effect,tAgree,tTodo⟩
  | @seq codePrefix tail whole head spine ih =>
    intro c rest env env' live agree todo executed
    rcases Symbolic.bind_ok.mp executed with ⟨⟨env₁,out₁⟩,first,second⟩
    cases out₁ with
    | some vs => simp [Pure.pure,Except.pure] at second
    | none =>
      have admin := seq_path a c initial start finish head whole rest live todo
      let d := { c with todo := .stmt head :: .stmt whole :: rest }
      obtain ⟨m,path,mLive,frame,effect,mAgree,mTodo⟩ :=
        pure_path a readonly protects d initial start finish head (.stmt whole::rest) env env₁
          (Split.live_todo live _) agree rfl first
      obtain ⟨t,afterPath,tLive,tFrame,tEffect,tAgree,tTodo⟩ := ih m rest env₁ env' mLive mAgree mTodo second
      exact ⟨t,admin.trans (path.trans afterPath),tLive,tFrame.trans frame,
        effect.trans (by simpa only [frame] using tEffect),tAgree,tTodo⟩


end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
