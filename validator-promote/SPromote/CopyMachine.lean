import SPromote.ScalarMachine
import SPromote.Ghost

/-!
[inferred] Typed parallel-frame transfers use sequential actual loads and
stores. This theorem connects the origin checker to the machine execution of
an entire save/reload sequence, including its register clobbers.
-- @ref LLP 0002.003#118-s4-the-route — execute call-live transfers rather than assuming a simultaneous copy.
-/
namespace SPromote.CopyMachine
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

inductive Copy (words : Nat) where
  | store (input : Fin 31) (slot : Fin words)
  | load (destination : Fin 31) (slot : Fin words)
  | move (destination input : Fin 31)
  deriving Repr, DecidableEq

def Copy.pair : Copy words → Nat × Nat
  | .store input slot => (ScalarMachine.slotName slot,input.val)
  | .load destination slot => (destination.val,ScalarMachine.slotName slot)
  | .move destination input => (destination.val,input.val)

def Copy.instruction : Copy words → Arm64.Instr
  | .store input slot => .memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))
  | .load destination slot => .memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))
  | .move destination input => Recipe.move destination input

def Copy.baseSafe : Copy words → Prop
  | .store .. => True
  | .load destination _ | .move destination _ => destination ≠ 6

instance (operation : Copy words) : Decidable operation.baseSafe := by
  cases operation <;> simp only [Copy.baseSafe] <;> infer_instance

theorem view_copy (base : Addr) (words : Nat) (state : Arm64.State) (operation : Copy words)
    (frameBase : state.x 6 = base) (nowrap : base.toNat+8*words ≤ 2^64) :
    WordView.view words base (Arm64.exec operation.instruction state) =
      Placement.copy operation.pair.1 operation.pair.2 (WordView.view words base state) := by
  cases operation with
  | store input slot => exact ScalarMachine.store_view base state input slot frameBase nowrap
  | load destination slot => exact ScalarMachine.load_view base state destination slot frameBase
  | move destination input => exact ScalarMachine.move_view base state destination input

theorem copy_base (state : Arm64.State) (operation : Copy words) (safe : operation.baseSafe) :
    (Arm64.exec operation.instruction state).x 6 = state.x 6 := by
  cases operation with
  | store input slot =>
    rw [Copy.instruction,show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,
      Recipe.store_offset _ _ _ _ _ (by decide)]
  | load destination slot =>
    rw [Copy.instruction,show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,
      Recipe.load_offset _ _ _ _ _ (by decide)]
    exact Recipe.write_reg_other state destination 6 _ (Ne.symm safe)
  | move destination input =>
    rw [Copy.instruction,Recipe.move_correct]
    exact Recipe.write_reg_other state destination 6 _ (Ne.symm safe)

theorem execute_view (base : Addr) (words : Nat) (state : Arm64.State) (operations : List (Copy words))
    (frameBase : state.x 6 = base) (nowrap : base.toNat+8*words ≤ 2^64)
    (safe : ∀ operation ∈ operations, operation.baseSafe) :
    WordView.view words base (Lower.execList (operations.map Copy.instruction) state) =
      Transfer.execute (operations.map Copy.pair) (WordView.view words base state) := by
  induction operations generalizing state with
  | nil => rfl
  | cons head tail ih =>
    simp only [List.map_cons,Lower.execList_cons]
    rw [ih _ ((copy_base state head (safe head (by simp))).trans frameBase)
      (fun operation member => safe operation (by simp [member]))]
    rw [view_copy base words state head frameBase nowrap]
    rfl

theorem execute_base (state : Arm64.State) (operations : List (Copy words))
    (safe : ∀ operation ∈ operations, operation.baseSafe) :
    (Lower.execList (operations.map Copy.instruction) state).x 6 = state.x 6 := by
  induction operations generalizing state with
  | nil => rfl
  | cons head tail ih =>
    simp only [List.map_cons,Lower.execList_cons]
    exact (ih _ (fun operation member => safe operation (by simp [member]))).trans
      (copy_base state head (safe head (by simp)))

theorem transfer_related (base : Addr) (words : Nat) (source target : Arm64.State)
    (beforePlan afterPlan : Nat → Nat) (live : List Nat) (operations : List (Copy words))
    (frameBase : target.x 6 = base) (nowrap : base.toNat+8*words ≤ 2^64)
    (safe : ∀ operation ∈ operations, operation.baseSafe)
    (checked : Transfer.check beforePlan afterPlan live (operations.map Copy.pair) = true)
    (related : Related beforePlan live (WordView.view words base source) (WordView.view words base target)) :
    Related afterPlan live (WordView.view words base source)
      (WordView.view words base (Lower.execList (operations.map Copy.instruction) target)) := by
  rw [execute_view base words target operations frameBase nowrap safe]
  exact Transfer.checked beforePlan afterPlan live _ _ _ checked related

#print axioms execute_view
#print axioms transfer_related
end SPromote.CopyMachine
