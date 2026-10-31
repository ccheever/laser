import SDscan.Split.Bridge.Statements
import SDscan.Split.Quote.OrdinaryPair

/-! [inferred] Footprints depend on access addresses and store ranges, which
the existing Quote live-register relation already preserves.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain each actual instruction's read and store footprint.
-/
namespace SDscan.Split.Bridge.SliceX1
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

theorem footprint_of_events (a : EntryInput) (slots : List Nat) (instruction : Instr)
    (s t : FragmentV1Machine.State)
    (events : Lower.accesses instruction s.machine = Lower.accesses instruction t.machine)
    (stores : Arm64.Conformance.stores instruction s.machine =
      Arm64.Conformance.stores instruction t.machine)
    (source : Footprint a slots instruction s) : Footprint a slots instruction t := by
  constructor
  · intro event member load byte bound
    exact source.reads event (events ▸ member) load byte bound
  · intro indirect address bytes member
    exact source.stores indirect address bytes (stores ▸ member)

theorem nonMemory_footprint (a : EntryInput) (slots : List Nat) (instruction : Instr)
    (noMemory : Quote.nonMemory instruction = true) (state : FragmentV1Machine.State) :
    Footprint a slots instruction state := by
  constructor
  · intro event member
    rw [Quote.nonMemory_events instruction noMemory state.machine] at member
    simp at member
  · intro _ address bytes member
    rw [Quote.no_stores instruction (Quote.nonMemory_readOnly instruction noMemory) state.machine] at member
    simp at member

theorem ordinary_events (i : Nat) (bound : i < 4359) (s t : Arm64.State)
    (same : Quote.RegisterAgree (Quote.Dead.live i) s t) :
    Lower.accesses (Quote.Dead.code i) s = Lower.accesses (Quote.Dead.code i) t ∧
    Arm64.Conformance.stores (Quote.Dead.code i) s =
      Arm64.Conformance.stores (Quote.Dead.code i) t := by
  by_cases noMemory : Quote.nonMemory (Quote.Dead.code i) = true
  · exact ⟨(Quote.nonMemory_events _ noMemory s).trans
        (Quote.nonMemory_events _ noMemory t).symm,
      (Quote.no_stores _ (Quote.nonMemory_readOnly _ noMemory) s).trans
        (Quote.no_stores _ (Quote.nonMemory_readOnly _ noMemory) t).symm⟩
  have family := Quote.family_checked i bound
  have inputs := Quote.live_inputs i bound
  generalize actual : Quote.Dead.code i = instruction at family inputs noMemory ⊢
  cases instruction <;> try (simp [Quote.nonMemory] at noMemory)
  case memory load size rt rn mode =>
    exact Quote.memory_events_equal load size rt rn mode s t
      (Quote.memory_address_live _ s t same load size rt rn mode inputs)
  all_goals simp [Quote.Families.accepted,SPromote.PureSound.supported,
    Quote.control,Quote.vectorControl] at family

theorem ordinary_footprint (a : EntryInput) (slots : List Nat) (i : Nat)
    (bound : i < 4359) (s t : FragmentV1Machine.State)
    (same : Quote.RegisterAgree (Quote.Dead.live i) s.machine t.machine)
    (source : Footprint a slots (Quote.Dead.code i) s) :
    Footprint a slots (Quote.Dead.code i) t := by
  have events := ordinary_events i bound s.machine t.machine same
  exact footprint_of_events a slots _ s t events.1 events.2 source

end SDscan.Split.Bridge.SliceX1
