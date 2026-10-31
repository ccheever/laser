import SDscan.Split.Quote.MemoryPremises.Theorem
import SDscan.Split.Quote.RootGuard.Actual

/-! [inferred] Actual root/ordinary-quote/escape read sites and their guards.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge source reads in the substituted quote and its immediate dispatch.
-/
namespace SDscan.Split.Quote.ReadSites
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def strictRegion (i : Nat) : Prop := 3671 ≤ i ∧ i ≤ 3675
def weakRegion (i : Nat) : Prop := 3676 ≤ i ∧ i ≤ 3691
def escapeRegion (i : Nat) : Prop := i = 3689 ∨ i = 3690 ∨ i = 3691
instance (i : Nat) : Decidable (strictRegion i) := inferInstanceAs (Decidable (_ ∧ _))
instance (i : Nat) : Decidable (weakRegion i) := inferInstanceAs (Decidable (_ ∧ _))
instance (i : Nat) : Decidable (escapeRegion i) := inferInstanceAs (Decidable (_ ∨ _))

def preserves11 (instruction : Instr) : Bool := match instruction with
  | .branch .. | .vecMovi .. | .vecCompare .. | .vecLogical .. | .vecShrn .. => true
  | .vecToGP _ _ rd _ _ => rd != 11
  | _ => scalarPreserves 11 instruction

def EdgeFacts (i j : Nat) : Prop :=
  ((j = 79 ∨ j = 3672 ∨ j = 3691) → ((i = 78 ∧ j = 79) ∨ (i = 3671 ∧ j = 3672) ∨ (i = 3690 ∧ j = 3691))) ∧
  ((j = 3670 ∨ j = 3685) → ((i = 3669 ∧ j = 3670) ∨ (i = 3684 ∧ j = 3685))) ∧
  (strictRegion j → ((i = 3670 ∧ j = 3671) ∨ (strictRegion i ∧ preserves11 (Dead.code i) = true ∧ preserves9 (Dead.code i) = true))) ∧
  (weakRegion j → ((i = 3675 ∧ j = 3676) ∨ (weakRegion i ∧ preserves11 (Dead.code i) = true ∧ preserves9 (Dead.code i) = true))) ∧
  (escapeRegion j → ((i = 3685 ∧ j = 3690) ∨ (escapeRegion i ∧ preserves11 (Dead.code i) = true ∧ preserves9 (Dead.code i) = true))) ∧
  (j = 3675 → i = 3674)
instance (i j : Nat) : Decidable (EdgeFacts i j) := inferInstanceAs (Decidable (_ ∧ _))
def pointCheck (i : Nat) : Bool := (Dead.next i).all (fun j => decide (EdgeFacts i j))
theorem edges_checked : (List.range 4359).all pointCheck = true := by decide +kernel

theorem edge_facts (i j : Nat) (bound : i < 4359) (member : j ∈ Dead.next i) : EdgeFacts i j :=
  of_decide_eq_true (List.all_eq_true.mp (List.all_eq_true.mp edges_checked i (List.mem_range.mpr bound)) j member)

def Facts (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ i, i < 4359 →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
    ((i = 79 ∨ i = 3672 ∨ i = 3691) → state.machine.x 1 = run.a.source) ∧
    ((i = 3670 ∨ i = 3685) → state.machine.flags = quoteFlags (state.machine.x 11) (state.machine.x 9)) ∧
    (strictRegion i → (state.machine.x 11).toNat < (state.machine.x 9).toNat) ∧
    (weakRegion i → (state.machine.x 11).toNat ≤ (state.machine.x 9).toNat) ∧
    (escapeRegion i → (state.machine.x 11).toNat < (state.machine.x 9).toNat) ∧
    (i = 3675 → state.machine.x 0 = state.machine.x 11+1)

end SDscan.Split.Quote.ReadSites
