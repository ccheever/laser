import S6.LexSpans.Entry
import Validator.Showcase.LexerCore.RootInit.EntryFacts

/-!
[observed] The frozen entry is constructible from S3's raw root input.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — an actual initial Scope witnesses the entry.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot

/-- The source parameters, before the body and with no inherited borrows. -/
def rootScope (a : EntryInput) (m : Mem) : Scope :=
  ⟨{locals := [("n",Val.nat .size a.n),("tok_cap",Val.nat .size a.tokenCapacity)],
    buffers := [sourceBuffer a,Simple.tokenBuffer a,refusalBuffer a,levelBuffer a,savedBuffer a],
    heap := {mem := m,initialized := entryInitialized lexerS3 a}},[],["b","n","tok_cap"]⟩

theorem root_entry (input : InputContract lexerS3 a m) :
    LexSpansEntry a (RootSplit.Init.config a m) (rootScope a m) := by
  refine ⟨RootSplit.Init.buffers input,RootSplit.Init.inputs a m,?_,?_,?_,?_,?_,?_,?_,?_,rfl,rfl,rfl⟩
  all_goals first
    | rfl
    | (intro name member; rfl)
    | (simp [Joint.Entry.source,Joint.Entry.tokens,rootScope,machineRead,Surface.Context.read,
        Surface.Context.set,sourceBuffer,Simple.tokenBuffer,refusalBuffer,levelBuffer,savedBuffer,
        List.find?,Surface.lift,Option.toExcept,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure])

#print axioms root_entry
end S6.LexSpans
