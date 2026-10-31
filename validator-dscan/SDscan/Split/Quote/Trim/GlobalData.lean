import SDscan.Split.Quote.Trim.ArgumentHomes
import SDscan.Split.Quote.Trim.Steps
import SDscan.Split.Quote.Trim.Flow
import SDscan.Split.Quote.ReachedFuture

/-! [inferred] Actual scalar trim entries and body backedges are closed
under the checked source control graph.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — establish bounded trim inputs on every reachable entry.
-/
namespace SDscan.Split.Quote.Trim
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def startRegion (i : Nat) : Prop := 1065 ≤ i ∧ i ≤ 1248
def bodyRegion (i : Nat) : Prop := 1066 ≤ i ∧ i ≤ 1248
instance (i : Nat) : Decidable (startRegion i) := inferInstanceAs (Decidable (_ ∧ _))
instance (i : Nat) : Decidable (bodyRegion i) := inferInstanceAs (Decidable (_ ∧ _))
def EntryEdges (i j : Nat) : Prop :=
  (startRegion j → ((i = 1064 ∧ j = 1065) ∨ (startRegion i ∧ preserves9 (Dead.code i) = true))) ∧
  (bodyRegion j → ((i = 1065 ∧ j = 1066) ∨ (bodyRegion i ∧ i < 1248)))
instance (i j : Nat) : Decidable (EntryEdges i j) := inferInstanceAs (Decidable (_ ∧ _))
def entryCheck (i : Nat) : Bool := (Dead.next i).all (fun j => decide (EntryEdges i j))
theorem entries_checked : (List.range 4359).all entryCheck = true := by decide +kernel

theorem entry_edges (i j : Nat) (bound : i < 4359) (member : j ∈ Dead.next i) : EntryEdges i j :=
  of_decide_eq_true (List.all_eq_true.mp (List.all_eq_true.mp entries_checked i (List.mem_range.mpr bound)) j member)

theorem preserves9_checked : (List.range (1248-1066)).all (fun k => preserves9 (Dead.code (1066+k))) = true := by decide +kernel

theorem body_preserves9 (i : Nat) (lo : 1066 ≤ i) (hi : i < 1248) : preserves9 (Dead.code i) = true := by
  have cell := List.all_eq_true.mp preserves9_checked (i-1066) (List.mem_range.mpr (by omega))
  have same : 1066+(i-1066) = i := by omega
  simpa only [same] using cell

theorem code1064 : Dead.code 1064 = .memory true .x 9 6 (.offset 0x50) := by decide +kernel
theorem code1065 : Dead.code 1065 = .memory true .x 11 6 (.offset 0x58) := by decide +kernel
theorem code128 : Dead.code 128 = .memory true .x 15 6 (.offset 0x450) := by decide +kernel

def StartKnown (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ i, startRegion i →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → (state.machine.x 9).toNat ≤ run.a.n
def BodyKnown (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ i, bodyRegion i →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → Facts (state.machine.x 9).toNat run.a.n i state.machine
structure Context (run : Run 2) (state : FragmentV1Machine.State) : Prop where
  start : StartKnown run state
  body : BodyKnown run state

end SDscan.Split.Quote.Trim
