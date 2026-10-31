import SDscan.Split.InlineIdent.Scalar.FrameMemory

/-! [inferred] Memory equations for scalar instruction lists without stores.
-- @ref LLP 0002.003#34-producers — establish a small reusable frame equation.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem scalar_nonstoring_memory (code : List Instr) (s : Arm64.State)
    (checked : ∀ instruction ∈ code, SShape.Split.Control.nonStoring instruction = true) :
    (Lower.execList code s).mem = s.mem := by
  induction code generalizing s with
  | nil => rfl
  | cons instruction rest ih =>
    rw [Lower.execList_cons,ih _ (fun next member => checked next (List.mem_cons_of_mem instruction member))]
    funext address
    apply Arm64.Conformance.exec_frame
    intro start width member
    rw [SShape.Split.Control.nonStoring_stores instruction (checked instruction (List.mem_cons_self ..)) s] at member
    contradiction

theorem scalar_private_memory (code : List Instr) (s : Arm64.State)
    (checked : ∀ instruction ∈ code, scalarPrivateCheck instruction = true)
    (base : Addr) (baseEq : s.x 6 = base) (nowrap : base.toNat+25904 ≤ 2^64)
    (address : Addr) (outside : OutsidePrivate base address) :
    (Lower.execList code s).mem address = s.mem address := by
  induction code generalizing s with
  | nil => rfl
  | cons instruction rest ih =>
    have current := checked instruction (List.mem_cons_self ..)
    simp only [scalarPrivateCheck,Bool.and_eq_true] at current
    have nextBase : (Arm64.exec instruction s).x 6 = base :=
      (scalar_frame_step _ instruction current.2 s 6 (by decide +kernel)).trans baseEq
    rw [Lower.execList_cons,ih _ (fun next member => checked next (List.mem_cons_of_mem instruction member)) nextBase]
    apply Arm64.Conformance.exec_frame
    exact scalar_private_store_outside instruction s current.1.1 current.1.2 base baseEq nowrap address outside
end SDscan.Split.InlineIdent
