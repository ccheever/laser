import Layout.Dscan.SlicePR.QuoteMacro
import SDscan.Split.Bridge.SliceX1.Access
import SDscan.Split.Bridge.SliceX1.Terminal

/-! [inferred] Ordinary Quote steps preserve the actual read addresses.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport the stronger source domain without a public-read projection.
-/
namespace Layout.Dscan.SlicePR.QuoteReads
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Bridge
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem ordinary_guard (run : Run 2) (i : Nat) (s t : FragmentV1Machine.State)
    (boundary : Quote.ContextBoundary run i s t)
    (source : ReadGuard run.a (Quote.Dead.code i) s) : ReadGuard run.a (Quote.Dead.code i) t := by
  intro size rt rn mode actual ordinary byte small
  have events := (SliceX1.ordinary_events i boundary.bound s.machine t.machine boundary.registers).1
  rw [actual] at events
  have addresses : (Arm64.address s.machine rn mode).1 = (Arm64.address t.machine rn mode).1 := by
    have equal := congrArg (fun events => (events.headD ⟨true,0,0⟩).addr) events
    exact equal
  rw [←addresses,←boundary.registers.pc]
  exact source size rt rn mode actual ordinary byte small

theorem terminal : ∀ (run : Run 2) (slots : List Nat), GoodSlots slots →
    ∀ (i : Nat) (s t : FragmentV1Machine.State) (future : Quote.Future run s),
      Quote.ContextBoundary run i s t → i ≠ 3669 → future.code = [Quote.Dead.code i] →
      PolicyPath (ReadFootprint run.a slots) future.code s →
      ∃ result : Quote.FutureResult run s t future,
        PolicyPath (ReadFootprint run.a slots) result.code t := by
  intro run slots _good i s t future boundary different last _source
  have eligible := Quote.last_control run i s t future boundary last
  have registers := Quote.branch_live (Quote.Dead.code i) eligible (Quote.Dead.live i) 0 s.machine t.machine
    boundary.registers (Quote.live_inputs i boundary.bound) (by intro needed; simp at needed)
    (by intro bit _ needed; simp at needed)
  have noMemory : Quote.nonMemory (Quote.Dead.code i) = true := by
    generalize actual : Quote.Dead.code i = instruction at eligible ⊢
    cases instruction <;> simp_all [Quote.control,Quote.nonMemory]
  have paired := Quote.nonMemory_pair run.a 0 (Quote.Dead.code i) noMemory s t registers
    boundary.memory boundary.ghosts
  have input : t.entry.input = run.a := by rw [boundary.targetEntry,run.entry.canonical]; rfl
  have pc : t.machine.pc = t.entry.input.imageBase+BitVec.ofNat 64 (4*i) := by
    rw [input,←boundary.registers.pc,boundary.sourcePC]
  have fetched := Quote.unchanged_fetched i boundary.bound different t boundary.runtime pc
  have path : Quote.TargetPath [Quote.Dead.code i] t := ⟨fetched.1,paired.safe,fetched.2,by
    intro instruction member
    have equal : instruction = Quote.Dead.code i := by simpa using member
    rw [equal]
    exact (Quote.source_decode_reserved i boundary.bound).2⟩
  refine ⟨⟨[Quote.Dead.code i],path,?_,?_,?_⟩,?_,trivial⟩
  · simpa only [last,Word.execute] using paired.registers
  · simpa only [last,Word.execute] using paired.memory
  · simpa only [last,Word.execute] using paired.ghosts
  · exact quiet_footprint run.a slots _ noMemory t

end Layout.Dscan.SlicePR.QuoteReads
