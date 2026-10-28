import S6.LexSpans.Entry
import Validator.Showcase.LexerCore.RootInit.EntryFacts
import Validator.Showcase.LexerCore.FrameReadyTwo

/-!
[inferred] The sole real root caller supplies the S3 buffers and immutable
initialization map, with no inherited loans, reservations or continuation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — identical contractual inputs at the source root.
-/
namespace S6.Root
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.LexSpans
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

/-- Parameter mutability matches beginArguments; writable buffers retain their
descriptor permissions. No output or scratch byte is initially initialized. -/
def sourceEntry (a : EntryInput) (m : Mem) : Scope :=
  { context := {
      locals := [("n",Val.nat .size a.n),("tok_cap",Val.nat .size a.tokenCapacity)]
      buffers := [sourceBuffer a,Simple.tokenBuffer a,refusalBuffer a,levelBuffer a,savedBuffer a]
      heap := {mem := m,initialized := entryInitialized lexerS3 a} }
    readonly := readonlyParams lexSpans }

/-- The root starts directly at the source body with an empty caller stack. -/
def sourceStart (a : EntryInput) (m : Mem) : Machine :=
  (sourceEntry a m).machine (.statements lexSpans.body) []

theorem root_entry (input : InputContract lexerS3 a m)
    (started : entryStart lexerS3 a m = .ok ir) :
    LexSpansEntry a ir (sourceEntry a m) := by
  have same := RootSplit.Init.entry_config started
  subst ir
  refine ⟨RootSplit.Init.buffers input,RootSplit.Init.inputs a m,
    ?_,?_,?_,?_,?_,?_,?_,?_,rfl,rfl,rfl⟩
  all_goals first
    | rfl
    | exact fun _ _ => rfl

theorem root_frame_ready (started : entryStart lexerS3 a m = .ok ir) :
    FrameReady lexSpansFn ir := by
  have same := RootSplit.Init.entry_config started
  subst ir
  have ready := frame_ready_two lexSpansFn
    ({mem := m,initialized := entryInitialized lexerS3 a} : State)
    (entryBuffers lexerS3 a) [] [.stmt lexSpansFn.body]
    "n@4773" "tok_cap@4807" (u64 a.n) (u64 a.tokenCapacity)
    ⟨lexSpansFn.locals[0],0,0⟩ ⟨lexSpansFn.locals[1],1,1⟩
    rfl rfl rfl rfl rfl rfl rfl (by intros; rfl) (by simp)
  have shift : (Hoare.CoreRules.indexedBindings lexSpansFn.locals).map
      (Hoare.CoreRules.shiftBinding 0) = Hoare.CoreRules.indexedBindings lexSpansFn.locals := by
    have identity : Hoare.CoreRules.shiftBinding 0 = id := by
      funext b
      cases b
      simp [Hoare.CoreRules.shiftBinding]
    rw [identity,List.map_id]
  simpa only [shift,Nat.zero_add,RootSplit.Init.config,RootSplit.Init.state,
    RootSplit.Init.frame,State.setCell] using ready

theorem root_callers (started : entryStart lexerS3 a m = .ok ir) : ir.callers = [] := by
  rw [RootSplit.Init.entry_config started]
  rfl

end S6.Root
