import SDscan.Split.Quote.SourceN.Step

/-! [inferred] Checked physical predecessors of root numeric facts.
-- @ref LLP 0002.003#34-producers — retain the real root position guard and LF cursor backedge.
-/
namespace SDscan.Split.Quote.RootGuard
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def posRegion (i : Nat) : Prop := 71 ≤ i ∧ i ≤ 113
def cursorRegion (i : Nat) : Prop := 76 ≤ i ∧ i ≤ 113
def strictRegion (i : Nat) : Prop := 78 ≤ i ∧ i ≤ 82
instance (i : Nat) : Decidable (posRegion i) := inferInstanceAs (Decidable (_ ∧ _))
instance (i : Nat) : Decidable (cursorRegion i) := inferInstanceAs (Decidable (_ ∧ _))
instance (i : Nat) : Decidable (strictRegion i) := inferInstanceAs (Decidable (_ ∧ _))

def preserves13 (instruction : Instr) : Bool := match instruction with
  | .branch .. | .vecMovi .. | .vecCompare .. | .vecLogical .. | .vecShrn .. => true
  | .vecToGP _ _ rd _ _ => rd != 13
  | _ => scalarPreserves 13 instruction

def framePosCheck (instruction : Instr) : Bool := readOnly instruction || match instruction with
  | .memory false size _ base (.offset off) => decide (base = 6 ∧ size = .x ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off ≠ 0x4a40)
  | _ => false

def EdgeFacts (i j : Nat) : Prop :=
  ((j = 69 ∨ j = 111) → ((i = 68 ∧ j = 69) ∨ (i = 110 ∧ j = 111))) ∧
  (j = 70 → i = 69) ∧
  (posRegion j → ((i = 70 ∧ j = 71) ∨ posRegion i)) ∧
  (cursorRegion j → ((i = 75 ∧ j = 76) ∨ (i = 82 ∧ j = 83) ∨ (cursorRegion i ∧ preserves13 (Dead.code i) = true))) ∧
  (strictRegion j → ((i = 77 ∧ j = 78) ∨ (strictRegion i ∧ preserves13 (Dead.code i) = true ∧ preserves9 (Dead.code i) = true))) ∧
  (j = 77 → i = 76)
instance (i j : Nat) : Decidable (EdgeFacts i j) := inferInstanceAs (Decidable (_ ∧ _))

def pointCheck (i : Nat) : Bool := (Dead.next i).all (fun j => decide (EdgeFacts i j))
theorem edges_checked : (List.range 4359).all pointCheck = true := by decide +kernel

theorem edge_facts (i j : Nat) (bound : i < 4359) (member : j ∈ Dead.next i) : EdgeFacts i j :=
  of_decide_eq_true (List.all_eq_true.mp (List.all_eq_true.mp edges_checked i (List.mem_range.mpr bound)) j member)

theorem frames_checked : (List.range (114-68)).all (fun k => framePosCheck (Dead.code (68+k))) = true := by decide +kernel

theorem frame_pos_checked (i : Nat) (lo : 68 ≤ i) (hi : i ≤ 113) : framePosCheck (Dead.code i) = true := by
  have cell := List.all_eq_true.mp frames_checked (i-68) (List.mem_range.mpr (by omega))
  have same : 68+(i-68) = i := by omega
  simpa only [same] using cell

theorem n9_at82 : SourceN.known9 82 = true := by decide +kernel

def word (run : Run 2) (state : FragmentV1Machine.State) : Addr := state.machine.mem.readLE (run.a.frames+0x4a40) 8
def Facts (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ i, i < 4359 →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
    ((i = 69 ∨ i = 111) → state.machine.x 0 = word run state) ∧
    (i = 70 → state.machine.flags = quoteFlags (word run state) (state.machine.x 9)) ∧
    (posRegion i → (word run state).toNat ≤ run.a.n) ∧
    (cursorRegion i → (state.machine.x 13).toNat ≤ run.a.n) ∧
    (strictRegion i → (state.machine.x 13).toNat < (state.machine.x 9).toNat) ∧
    (i = 77 → state.machine.flags = quoteFlags (state.machine.x 13) (state.machine.x 9))

end SDscan.Split.Quote.RootGuard
