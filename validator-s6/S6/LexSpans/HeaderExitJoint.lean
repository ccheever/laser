import S6.LexSpans.OuterValues

/-!
[inferred] The false outer test retains the exact source Scope and consumes
no body. Its checked IR admission yields matching full post-loop resources.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired exhausted-input outer exit.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem header_exit_source_joint (header : Header a head scope) (schema : Schema.StateOK scope) (finished : head.s.base=a.n) :
    ∃ t, Path a head.c t ∧ ExitInfo a t head.s head.count a.n ∧ OutputView a t scope head.s head.count a.n := by
  obtain ⟨t,path,root,constants,todo⟩ := RootPhysical.header_admission a head header.ir
  have finite := RootPhysical.path_of_read header.ir.2.2.1 path
  rcases path with ⟨count,steps,safe,immutable,frame,callers,effect⟩
  have view := (RootView.of_header header schema).read frame callers effect
  have info : ExitInfo a t head.s head.count a.n := by
    refine ⟨view.ir,?_,by omega,Nat.le_refl _,?_,?_,?_,view.irConsumed,?_⟩
    · have := root.2.2.2.1
      omega
    · intro _; exact ⟨finished,rfl⟩
    · simpa only [←finished] using root.2.2.2.2.2.2.2.2.2.1
    · simpa only [RootBudget,pendingNewline,finished] using root.2.2.2.2.2.2.2.2.2.2
    · simpa only [finished,Nat.lt_irrefl,↓reduceIte] using todo
  exact ⟨t,finite,info,view.output⟩

#print axioms header_exit_source_joint
end S6.LexSpans
