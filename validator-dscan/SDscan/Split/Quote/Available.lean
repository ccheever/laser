import SDscan.Split.Quote.HeapMemory

/-! [inferred] Source read permission survives every executed prefix through
the initialized ghost, regardless of how that prefix changes private homes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — widen reads only inside the canonical padded source region.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def SourceAvailable (a : EntryInput) (state : FragmentV1Machine.State) : Prop :=
  ∀ offset width, 0 < width → offset+width ≤ a.n+64 →
    FragmentV1Machine.AccessAllowed state ⟨true,a.source+BitVec.ofNat 64 offset,width⟩

theorem SourceAvailable.after (a : EntryInput) (state : FragmentV1Machine.State)
    (available : SourceAvailable a state) (code : List Arm64.Instr) :
    SourceAvailable a (Word.execute code state) := by
  intro offset width positive bound
  obtain ⟨nowrap,region,member,regionWrap,lower,upper,initialized⟩ := available offset width positive bound
  refine ⟨nowrap,region,?_,regionWrap,lower,upper,?_⟩
  · rw [Word.execute_entry]
    exact member
  · intro i hi
    exact initialized_mono code state _ (initialized i hi)

theorem source_available (run : Run 2) : SourceAvailable run.a (sourceInitial run) := by
  intro offset width positive bound
  exact Contract.source_read (before 2) run.a _ _
    (Reference.admitted 2 run.a run.memory run.target run.contract run.machine run.entry)
    (Reference.machine 2 run.a run.memory run.target run.machine)
    (Reference.artifact 2 run.a run.target run.entry) offset width positive bound

theorem available_pair (a : EntryInput) (s t : FragmentV1Machine.State)
    (available : SourceAvailable a s) (regions : s.entry.regions = t.entry.regions)
    (ghosts : s.initialized = t.initialized) : SourceAvailable a t := by
  intro offset width positive bound
  exact (allowed_congr s t regions ghosts _).mp (available offset width positive bound)

theorem SourceAvailable.qread (a : EntryInput) (state : FragmentV1Machine.State)
    (available : SourceAvailable a state) (source : state.machine.x 1 = a.source)
    (cursor : (state.machine.x 11).toNat ≤ a.n) :
    FragmentV1Machine.AccessAllowed state ⟨true,state.machine.x 1+state.machine.x 11,16⟩ := by
  rw [source]
  have read := available (state.machine.x 11).toNat 16 (by decide) (by omega)
  simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using read

#print axioms source_available
end SDscan.Split.Quote
