import S6.LexSpans.AdvanceJoint
import S6.LexSpans.OutputView

/-!
[inferred] A source line either reaches its actual advanced header (normal or
continue), or breaks with matching post-loop resources and consumed value.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired outer-line continuation boundary.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit

def NextLine (a : EntryInput) (oldBase : Nat) (c : Config) (scope : Scope) (flow : Surface.Flow) : Prop :=
  ((flow=.normal ∨ flow=.continueLoop) ∧ ∃ head, Header a head scope ∧ Schema.StateOK scope ∧ head.c=c ∧ oldBase<head.s.base ∧ head.previous=some [a.n-oldBase]) ∨
  (flow=.breakLoop ∧ ∃ state count consumed, ExitInfo a c state count consumed ∧ OutputView a c scope state count consumed)

theorem next_line_header (header : Header a head scope) (schema : Schema.StateOK scope) (advanced : oldBase<head.s.base)
    (flow : mode=.normal ∨ mode=.continueLoop) (previous : head.previous=some [a.n-oldBase]) : NextLine a oldBase head.c scope mode :=
  Or.inl ⟨flow,head,header,schema,rfl,advanced,previous⟩

theorem next_line_exit (info : ExitInfo a c state count consumed) (view : OutputView a c scope state count consumed) :
    NextLine a oldBase c scope .breakLoop := Or.inr ⟨rfl,state,count,consumed,info,view⟩

end S6.LexSpans
