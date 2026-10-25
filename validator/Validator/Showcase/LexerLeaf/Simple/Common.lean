import Validator.Showcase.LexerLeaf.Contracts
import Validator.Showcase.FragmentV1Rules.Pure

/-!+[inferred] Bridge from reusable scalar execution rules to the frozen helper
contracts. The bridge supplies the full `Effect`, including future cells and
immutable parameters, rather than only a returned value.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — helper effects and finite safe return.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare

theorem agrees_of_inputs (h : Inputs c env) : Symbolic.Agrees c.frame c.state env := by
  intro n v hv
  unfold Symbolic.read at hv
  cases he : env.find? (·.1 == n) with
  | none => simp [he, Option.toExcept] at hv
  | some pair =>
    have hm := List.mem_of_find?_eq_some he
    have hn : (pair.1 == n) = true := @List.find?_some (Name × Value)
      (fun pair => pair.1 == n) pair env he
    have hn : pair.1 = n := of_decide_eq_true hn
    have hv' : pair.2 = v := by simpa [he, Option.toExcept] using hv
    simpa only [hn, hv'] using h pair hm

theorem segment_callers (h : Segment p stmt c exit_ vs t n) : t.callers = c.callers := by
  cases h <;> assumption

theorem effect_of_local (ready : FrameReady fn before) (frame : t.frame = before.frame)
    (callers : t.callers = before.callers)
    (h : LocalEffect before.frame (fn.params.flatMap paramNames) before.state t.state) :
    Effect fn before t (fun _ => False) := by
  refine ⟨frame, callers, Nat.le_of_eq h.1.symm, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · intro cell hc
    have hc' : before.state.nextCell ≤ cell := by simpa [h.1] using hc
    rw [h.2.2.2.2.1 cell (by
      intro b hb
      have bound := (ready.2.2.2.2.1 b hb).1
      omega)]
    exact ready.2.2.2.2.2.2.2.2.1 cell hc'
  · intro addr _; exact ⟨congrFun h.2.1 addr, congrFun h.2.2.1 addr⟩
  · intro addr ha; simpa only [h.2.2.1] using ha
  · intro cell _ outside; exact h.2.2.2.2.1 cell outside
  · intro name hn _; rw [frame]; exact h.2.2.2.2.2 name hn
  · exact ⟨[], by simpa using h.2.2.2.1, by simp⟩

/-- A successful symbolic scalar execution instantiates the frozen contract for
every allocation satisfying `FrameReady`, with arbitrary live callers. -/
theorem pure_summary (a : EntryInput) (fn : Function) (before : Config)
    (env : Symbolic.Env) (vs : List Value)
    (lookup : lexerS3.function fn.name = .ok fn)
    (executed : ∃ env', Symbolic.exec fn.locals (fn.params.flatMap paramNames)
      Symbolic.noLengths env fn.body = .ok (env', some vs)) :
    FunctionSummary lexerS3 a fn.name
      (fun t => Entry fn before t ∧ Inputs t env)
      (returns fun out t => out = vs ∧ Effect fn before t (fun _ => False) ∧
        t.state.accesses = before.state.accesses) := by
  intro fn' hfn
  rw [lookup] at hfn
  cases hfn
  apply Checked.triple
  intro c hc
  rcases hc with ⟨_,⟨rfl,ready⟩,inputs⟩
  obtain ⟨env',hexec⟩ := executed
  obtain ⟨t,hpath,hframe,heffect,ha⟩ := Symbolic.exec_sound lexerS3 a fn.body c
    ready.2.2.1 ready.2.2.2.1 (agrees_of_inputs inputs)
    (Symbolic.noLengths_sound c.frame c.state) hexec
  exact ⟨.returned,vs,t,hpath,rfl,
    effect_of_local ready hframe (segment_callers hpath.segment) heffect, heffect.2.2.2.1⟩

#print axioms pure_summary
end Validator.Showcase.FragmentV1.Lexer.Simple
