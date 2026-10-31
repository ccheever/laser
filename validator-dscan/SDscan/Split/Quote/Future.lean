import SDscan.Split.Quote.Available
import SDscan.Split.Quote.SourceFetch

/-! [inferred] A source future is a suffix of an actual canonical execution.
Consuming an independently located snippet inherits its safety and preserves
the observation and ABI of that same original execution.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain the frozen predecessor's actual source witness.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def SourceReachable (run : Run 2) (state : FragmentV1Machine.State) : Prop :=
  ∃ head, state = Word.execute head (sourceInitial run) ∧
    Word.Safe head (sourceInitial run) ∧ Word.Located sourceImage head (sourceInitial run)

structure Future (run : Run 2) (state : FragmentV1Machine.State) where
  code : List Arm64.Instr
  located : Word.Located sourceImage code state
  safe : Word.Safe code state
  returned : (Word.execute code state).machine.pc = run.target.entry.machine.x 30
  observed : (before 2).machine.observation run.a (Word.execute code state) = some run.observation
  abi : ABIFrame (sourceInitial run).entry.machine (Word.execute code state).machine
  history : SourceReachable run state

theorem Future.entry (run : Run 2) (state : FragmentV1Machine.State) (future : Future run state) :
    state.entry = (sourceInitial run).entry := by
  obtain ⟨head,rfl,_safe,_located⟩ := future.history
  exact Word.execute_entry head (sourceInitial run)

theorem Future.available (run : Run 2) (state : FragmentV1Machine.State) (future : Future run state) :
    SourceAvailable run.a state := by
  obtain ⟨head,rfl,_safe,_located⟩ := future.history
  exact SourceAvailable.after run.a (sourceInitial run) (source_available run) head

theorem located_reserved (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (located : Word.Located sourceImage code state) : ∀ instruction ∈ code, ReservedInstruction instruction := by
  intro instruction member
  apply source_placement.2.2.2.2.2.2.2.2.2.2.1
  exact Word.located_member sourceImage code state located instruction member

theorem Future.frame (run : Run 2) (state : FragmentV1Machine.State) (future : Future run state) :
    state.machine.x 6 = run.a.frames := by
  obtain ⟨head,rfl,_safe,located⟩ := future.history
  have kept := (Word.reserved_execute head (sourceInitial run) (located_reserved head _ located)).2.1
  exact kept.trans run.machine.2.2.2.2.2.2.2.2

theorem initial_future (run : Run 2) (path : SourcePath run) : Nonempty (Future run (sourceInitial run)) := by
  refine ⟨⟨path.instructions,source_located run path,path.safe,?_,path.observed,path.abi,?_⟩⟩
  · have returned := path.returned
    change (Word.execute path.instructions (sourceInitial run)).machine.pc = run.target.machine.x 30 at returned
    rw [run.entry.canonical]
    exact returned
  · exact ⟨[],rfl,trivial,trivial⟩

theorem Future.consume (run : Run 2) (state : FragmentV1Machine.State) (future : Future run state)
    (proposed : List Arm64.Instr) (located : Word.Located sourceImage proposed state) :
    ∃ next : Future run (Word.execute proposed state), future.code = proposed++next.code := by
  obtain ⟨safe,tail,split⟩ := safe_source_candidate run state (future.entry run state) proposed future.code
    located future.located future.safe future.returned
  have remainderLocated := future.located
  have remainderSafe := future.safe
  have returned := future.returned
  have observed := future.observed
  have abi := future.abi
  rw [split,Word.located_append] at remainderLocated
  rw [split,Word.safe_append] at remainderSafe
  rw [split,Word.execute_append] at returned observed abi
  have history : SourceReachable run (Word.execute proposed state) := by
    obtain ⟨head,equal,headSafe,headLocated⟩ := future.history
    refine ⟨head++proposed,?_,?_,?_⟩
    · rw [Word.execute_append,←equal]
    · rw [Word.safe_append,←equal]
      exact ⟨headSafe,safe⟩
    · rw [Word.located_append,←equal]
      exact ⟨headLocated,located⟩
  exact ⟨⟨tail,remainderLocated.2,remainderSafe.2,returned,observed,abi,history⟩,split⟩

#print axioms Future.consume
end SDscan.Split.Quote
