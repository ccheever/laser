import Validator.Showcase.LexerCore.ScanQuotedColor.QuoteLoop

/-!
[inferred] The full quoted-string arm initializes, scans, and executes its actual close/refusal tail.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose refusal 4/5 and string candidate 3.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def quoteClosed : Stmt := left (left (right quoteArm))
def initEnv (pos finish : Nat) : Symbolic.Env :=
  [("$initializer212",.bool false),("i@1393",u64 (pos+1)),("$assignmentRhs211",u64 1),
    ("$compoundPlace210",u64 pos),("i@1393",u64 pos),("end@1289",u64 finish)]
def closedInput (pos finish : Nat) : Symbolic.Env :=
  [("$initializer212",.bool false),("i@1393",u64 (pos+1)),("end@1289",u64 finish)]
def closedEnv (pos finish : Nat) : Symbolic.Env := ("closed@2835",.bool false)::closedInput pos finish

theorem quote_init_run (bound : pos+1 ≤ 9007199254740991) :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a) fetch)
      LaserFragment.fn_934.locals quoteKeep (sourceLengths a) [("i@1393",u64 pos),("end@1289",u64 finish)]
      quoteInitialization = .ok (initEnv pos finish,.normal) := by
  apply Symbolic.cert_seq
  · apply Symbolic.cert_seq
    · exact Symbolic.cert_assign rfl rfl (by decide) rfl
    · exact Symbolic.cert_assign rfl rfl (by decide) rfl
  · apply Symbolic.cert_seq
    · apply Symbolic.cert_guard
      exact safe_expr (by rfl) (by rfl) (safe_size_add pos 1 bound)
    · apply Symbolic.cert_seq
      · apply Symbolic.cert_assign (value := u64 (pos+1))
        · exact binary_expr (by rfl) (by rfl) (add_eval pos 1)
        · rfl
        · decide
        · rfl
      · exact Symbolic.cert_assign rfl rfl (by decide) rfl

theorem quote_closed_run :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a) fetch)
      LaserFragment.fn_934.locals quoteKeep (sourceLengths a) (closedInput pos finish) quoteClosed =
        .ok (closedEnv pos finish,.normal) := by rfl

def afterEnv (closed : Bool) (pos finish : Nat) : Symbolic.Env :=
  [("closed@2835",.bool closed),("i@1393",u64 pos),("end@1289",u64 finish)]
def afterOut (closed : Bool) (pos finish : Nat) : Symbolic.Env :=
  if closed then [("kind@1773",u32 3),("$assignmentRhs254",u32 3)] ++ afterEnv closed pos finish
  else afterEnv closed pos finish

theorem quote_after_run (closed : Bool) :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a) fetch)
      LaserFragment.fn_934.locals quoteKeep (sourceLengths a) (afterEnv closed pos finish) quoteAfterLoop =
        .ok (afterOut closed pos finish,if closed then .normal else .returned [u32 5]) := by cases closed <;> rfl

theorem read_live (live : LiveFrame fn c) (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : ReadEffect readonly c.frame c.state t.state) : LiveFrame fn t := by
  have ghost : LiveFrame fn {t with state := {t.state with accesses := c.state.accesses}} :=
    live.local frame callers effect.1
  exact live.after frame callers (Nat.le_of_eq (show t.state.nextCell = c.state.nextCell from effect.1.1).symm) ghost.fresh

theorem read_exec (src : Source a c) (live : LiveFrame LaserFragment.fn_934 c)
    (input : Inputs c env)
    (run : Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a)
      (Symbolic.byteFetch "b" a.source (a.n+64) c.state.mem)) LaserFragment.fn_934.locals quoteKeep
        (sourceLengths a) env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      ReadEffect quoteKeep c.frame c.state t.state ∧ Symbolic.Agrees t.frame t.state env' := by
  obtain ⟨t,path,frame,effect,agree,_⟩ := Symbolic.execControlRead_sound lexerS3 a stmt c live.shape live.distinct
    (agrees_of_inputs input) (source_lengths src) (source_fetch src) run
  exact ⟨t,path,frame,effect,agree⟩

 theorem quote_arm_checked (a : EntryInput) (c : Config) (pos finish : Nat)
    (src : Source a c) (live : LiveFrame LaserFragment.fn_934 c)
    (input : Inputs c [("i@1393",u64 pos),("end@1289",u64 finish)])
    (inside : pos < finish) (bound : finish ≤ a.n) :
    ∃ t exit values next, Checked lexerS3 a quoteArm c exit values t ∧ t.frame = c.frame ∧
      ReadEffect quoteKeep c.frame c.state t.state ∧ LiveFrame LaserFragment.fn_934 t ∧
      pos < next ∧ next ≤ finish ∧ t.frame.read t.state "i@1393" = .ok (u64 next) ∧
      ((exit = .normal ∧ values = [] ∧ t.frame.read t.state "kind@1773" = .ok (u32 3)) ∨
        (exit = .returned ∧ (values = [u32 4] ∨ values = [u32 5]))) := by
  have hn : a.n ≤ 16777214 := src.1.1.1
  let tail := right quoteArm
  let d0 := {c with todo := .stmt tail :: c.todo}
  obtain ⟨r,init,fr,er,ar⟩ := read_exec (c := d0) src (Split.live_todo live _) input (quote_init_run (by omega))
  have lr := read_live (Split.live_todo live d0.todo) fr (quote_scope init) er
  have sr := source_of_read src fr er
  let d1 := {r with todo := .stmt quoteLoop :: .stmt quoteAfterLoop :: c.todo}
  obtain ⟨u,closed,fu,eu,au⟩ := read_exec (c := d1) sr (Split.live_todo lr _)
    (inputs_of_agrees ar (by
      intro nv hm
      simp only [closedInput,List.mem_cons,List.mem_nil_iff,or_false] at hm
      rcases hm with rfl | rfl | rfl <;> rfl)) quote_closed_run
  have lu := read_live (Split.live_todo lr d1.todo) fu (quote_scope closed) eu
  have su := source_of_read sr fu eu
  let loopBase := {u with todo := .stmt quoteAfterLoop :: c.todo}
  have qInputs : Inputs loopBase (quoteEnv (pos+1) finish) := by
    apply inputs_of_agrees au
    intro nv hm
    simp only [quoteEnv,List.mem_cons,List.mem_nil_iff,or_false] at hm
    rcases hm with rfl | rfl | rfl <;> rfl
  have qFacts : QuoteFrame a finish loopBase (pos+1) := ⟨su,Split.live_todo lu _,qInputs⟩
  obtain ⟨v,exit,values,loop,fv,ev,next,lower,upper,sv,lv,reads,post⟩ :=
    quote_loop a loopBase (pos+1) finish qFacts (by omega) bound
  have pair : Checked lexerS3 a (.seq quoteClosed quoteLoop)
      {r with todo := .stmt quoteAfterLoop :: c.todo} exit values v := checked_seq closed loop
  have fvr : v.frame = r.frame := fv.trans fu
  have prefixEffect : ReadEffect quoteKeep c.frame c.state v.state :=
    er.trans (by simpa only [fr,d0,d1] using eu.trans (by simpa only [loopBase,fu,d1] using ev))
  have frameVC : v.frame = c.frame := fvr.trans fr
  rcases post with ⟨rfl,rfl,rest,tag,tagRead⟩ | ⟨rfl,rfl⟩
  · have afterInputs : Inputs v (afterEnv tag next finish) := by
      intro nv hm
      simp only [afterEnv,List.mem_cons,List.mem_nil_iff,or_false] at hm
      rcases hm with rfl | rfl | rfl
      · exact tagRead ("closed@2835",.bool tag) (by simp)
      · exact reads ("i@1393",u64 next) (by simp)
      · exact reads ("end@1289",u64 finish) (by simp)
    let afterBase := {v with todo := c.todo}
    obtain ⟨t,after,ft,et,afterAgree⟩ := read_exec (c := afterBase) sv (Split.live_todo lv _) afterInputs (quote_after_run tag)
    have both := checked_seq (c := {r with todo := c.todo}) pair after
    have whole : Checked lexerS3 a quoteArm c (if tag then .normal else .returned) (if tag then [] else [u32 5]) t := by
      rw [quote_arm_shape]
      cases tag <;> exact checked_seq init both
    have effect := prefixEffect.trans (by simpa only [afterBase,frameVC] using et)
    have frame := ft.trans frameVC
    have liveT := read_live live frame (quote_scope whole) effect
    have cursorRead : t.frame.read t.state "i@1393" = .ok (u64 next) := afterAgree _ _ (by cases tag <;> rfl)
    refine ⟨t,_,_,next,whole,frame,effect,liveT,by omega,upper,cursorRead,?_⟩
    cases tag
    · exact Or.inr ⟨rfl,Or.inr rfl⟩
    · exact Or.inl ⟨rfl,rfl,afterAgree _ _ rfl⟩
  · have tailPath : Checked lexerS3 a tail {r with todo := c.todo} .returned [u32 4] v := by
      change Checked lexerS3 a (.seq (.seq quoteClosed quoteLoop) quoteAfterLoop) _ _ _ _
      exact checked_seq_exit pair (by decide)
    have whole : Checked lexerS3 a quoteArm c .returned [u32 4] v := by
      have shape : quoteArm = .seq quoteInitialization tail := rfl
      rw [shape]
      exact checked_seq init tailPath
    exact ⟨v,.returned,[u32 4],next,whole,frameVC,prefixEffect,lv,by omega,upper,
      reads ("i@1393",u64 next) (by simp),Or.inr ⟨rfl,Or.inl rfl⟩⟩

#print axioms quote_arm_checked
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
