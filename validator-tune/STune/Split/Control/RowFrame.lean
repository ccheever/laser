import STune.Split.Control.Invariant

/-!
[inferred] Non-storing instructions preserve all read bytes and initialized
saved-link cells. The actual link-register relation is supplied separately.
-- @ref LLP 0002.003#34-producers — compose scalar and control steps without a memory premise.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle SPromote.Context.proposal

structure CoreResult (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (environment : Variable → Addr) (after : Symbolic.Pair) : Prop where
  heap : Heap run (Word.exec (Certificate.source index) source) (optional (selected index) target)
  sourceData : DataHolds after.source environment (Word.exec (Certificate.source index) source).machine
  targetData : DataHolds after.target environment (optional (selected index) target).machine

theorem no_stores_heap (run : Run) (index : Nat) (bound : index < 6027)
    (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (left : Arm64.Conformance.stores (Certificate.source index) source.machine = [])
    (right : ∀ instruction, selected index = some instruction → Arm64.Conformance.stores instruction target.machine = [])
    (link : ReturnOrigin run ((Word.exec (Certificate.source index) source).machine.x 30)
      ((optional (selected index) target).machine.x 30)) :
    Heap run (Word.exec (Certificate.source index) source) (optional (selected index) target) := by
  have sourceFrame := SPromote.MemoryFrame.no_stores (fun _ => True) (Certificate.source index) source left
  have targetFrame : ∀ address, (optional (selected index) target).machine.mem address = target.machine.mem address := by
    cases chosen : selected index with
    | none => intro address; rfl
    | some instruction => intro address; exact (SPromote.MemoryFrame.no_stores (fun _ => True) instruction target (right instruction chosen) address trivial).1
  apply heap_advance run index bound source target heap ?_ link ?_
  · intro address member
    exact (sourceFrame address trivial).1.trans ((heap.bytes address member).trans (targetFrame address).symm)
  · apply link_words_frame run.a.frames (ReturnOrigin run) source target _ _ heap.words
    · intro offset member byte bound
      exact sourceFrame _ trivial
    · intro offset member byte bound
      exact targetFrame _

end STune.Split.Control
