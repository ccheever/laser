import Validator.Showcase.LexerCore.ScanQuotedColor.QuoteBody

/-!
[inferred] Inner-loop headers retain all outer state fields and the captured token start.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — read-only inner-loop execution.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure QuoteFrame (a : EntryInput) (finish : Nat) (c : Config) (pos : Nat) : Prop where
  source : Source a c
  live : LiveFrame LaserFragment.fn_934 c
  inputs : Inputs c (quoteEnv pos finish)

theorem QuoteFrame.todo (facts : QuoteFrame a finish c pos) (todo : List Task) :
    QuoteFrame a finish {c with todo := todo} pos :=
  ⟨facts.source,Split.live_todo facts.live todo,facts.inputs⟩

theorem quote_scope (h : Checked p a stmt c exit values t) : t.callers = c.callers := by
  cases h.segment <;> assumption

 theorem quote_frame_read (facts : QuoteFrame a finish c pos)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : ReadEffect quoteKeep c.frame c.state t.state)
    (i : t.frame.read t.state "i@1393" = .ok (u64 next))
    (closed : t.frame.read t.state "closed@2835" = .ok (.bool false)) :
    QuoteFrame a finish t next := by
  have endRead : t.frame.read t.state "end@1289" = .ok (u64 finish) := by
    have preserved := effect.1.2.2.2.2.2 "end@1289" (by simp [quoteKeep,scanReadonly])
    change c.frame.read t.state "end@1289" = c.frame.read c.state "end@1289" at preserved
    rw [frame,preserved]
    exact facts.inputs ("end@1289",u64 finish) (by simp [quoteEnv])
  have live : LiveFrame LaserFragment.fn_934 {t with state := {t.state with accesses := c.state.accesses}} :=
    facts.live.local frame callers effect.1
  refine ⟨source_of_read facts.source frame effect,
    facts.live.after frame callers (Nat.le_of_eq (show t.state.nextCell = c.state.nextCell from effect.1.1).symm) live.fresh,?_⟩
  intro nv hn
  simp only [quoteEnv,List.mem_cons,List.mem_nil_iff,or_false] at hn
  rcases hn with rfl | rfl | rfl <;> assumption

 theorem quote_exec (facts : QuoteFrame a finish c pos)
    (input : Inputs c env)
    (run : Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a)
      (Symbolic.byteFetch "b" a.source (a.n+64) c.state.mem)) LaserFragment.fn_934.locals quoteKeep
        (sourceLengths a) env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      ReadEffect quoteKeep c.frame c.state t.state ∧ Symbolic.Agrees t.frame t.state env' ∧
      Symbolic.ExitStack flow c t := by
  exact Symbolic.execControlRead_sound lexerS3 a stmt c facts.live.shape facts.live.distinct
    (agrees_of_inputs input) (source_lengths facts.source) (source_fetch facts.source) run

 theorem quote_prepare (facts : QuoteFrame a finish c pos) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ t, Checked lexerS3 a quotePrep c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect quoteKeep c.frame c.state t.state ∧ QuoteFrame a finish t pos ∧
      evalBool t.frame t.state quoteCondition = .ok (decide (pos < finish)) := by
  obtain ⟨t,path,frame,effect,agree⟩ := Symbolic.exec_sound lexerS3 a quotePrep c facts.live.shape facts.live.distinct
    (agrees_of_inputs facts.inputs) (Symbolic.noLengths_sound c.frame c.state) quote_prep_run
  have readEffect := ReadEffect.localUpdate effect
  have callers : t.callers = c.callers := by cases path.segment <;> assumption
  have i : t.frame.read t.state "i@1393" = .ok (u64 pos) := agree _ _ (by rfl)
  have closed : t.frame.read t.state "closed@2835" = .ok (.bool false) := agree _ _ (by rfl)
  have finalFacts := quote_frame_read facts frame callers readEffect i closed
  refine ⟨t,path,frame,readEffect,finalFacts,?_⟩
  unfold evalBool
  rw [Symbolic.eval_sound agree (Symbolic.noLengths_sound _ _) _ _
    (quote_test pos finish bound ordered facts.source.1.1.1)]
  rfl

 theorem quote_frame_reads (facts : QuoteFrame a finish c pos) :
    Inputs c [("i@1393",u64 pos),("end@1289",u64 finish)] := by
  intro nv hn
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at hn
  rcases hn with rfl | rfl
  · exact facts.inputs ("i@1393",u64 pos) (by simp [quoteEnv])
  · exact facts.inputs ("end@1289",u64 finish) (by simp [quoteEnv])

#print axioms quote_prepare
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
