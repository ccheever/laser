import STune.Split.Control.Address
import STune.Split.Control.Initial
import SClean.LoadInterpretation

/-!
[inferred] Offset and indexed memory instructions have the same scalar load
and store semantics at their effective address. Fresh values denote actual
reads, while an LR load is handled only by the code-origin invariant.
-- @ref LLP 0002.003#34-producers — interpret routed memory operations using real byte reads.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def plainMode : Address → Prop
  | .offset _ | .reg .. => True
  | _ => False

theorem plain_writeback (state : Arm64.State) (base : Reg) (mode : Address) (plain : plainMode mode) :
    (Arm64.address state base mode).2 = none := by
  cases mode <;> first | rfl | contradiction

theorem memory_plain (state : Arm64.State) (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (plain : plainMode mode) :
    Arm64.exec (.memory load size rt rn mode) state =
      Arm64.exec (.memory load size rt rn (.offset ((Arm64.address state rn mode).1-state.readX rn true))) state := by
  have shape : Arm64.address state rn mode = ((Arm64.address state rn mode).1,none) := by
    apply Prod.ext
    · rfl
    · exact plain_writeback state rn mode plain
  have arithmetic : state.readX rn true+((Arm64.address state rn mode).1-state.readX rn true) =
      (Arm64.address state rn mode).1 := by bv_omega
  change {Arm64.execMemory state load size rt rn mode with pc := state.pc+4} =
    {Arm64.execMemory state load size rt rn (.offset _) with pc := state.pc+4}
  unfold Arm64.execMemory
  rw [shape]
  dsimp only [Arm64.address,Arm64.writeback]
  dsimp only [Arm64.address] at arithmetic
  rw [arithmetic]

theorem memory_load_view (state : Arm64.State) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (plain : plainMode mode) (scalar : size ≠ .q) (q : Nat) (valid : q < 31 ∨ q = 32 ∨ q = 33) :
    view (Arm64.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) state) q =
      if q = rt.val then (state.mem.readLE (Arm64.address state (Recipe.reg rn) mode).1 size.bytes).setWidth 64 else view state q := by
  rw [memory_plain state true size (Recipe.reg rt) (Recipe.reg rn) mode plain]
  rw [←view_bridge 0 _ q valid,SClean.LoadInterpretation.view 0 state size rt rn _ scalar]
  simp only [SClean.LoadInterpretation.value,view_bridge 0 state q valid]
  have arithmetic : state.x rn+((Arm64.address state (Recipe.reg rn) mode).1-state.readX (Recipe.reg rn) true) =
      (Arm64.address state (Recipe.reg rn) mode).1 := by
    rw [Recipe.read_reg]
    bv_omega
  rw [arithmetic]

theorem memory_store_view (state : Arm64.State) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (plain : plainMode mode) (scalar : size ≠ .q) (q : Nat) (valid : q < 31 ∨ q = 32 ∨ q = 33) :
    view (Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) state) q = view state q := by
  rw [memory_plain state false size (Recipe.reg rt) (Recipe.reg rn) mode plain,
    Recipe.store_offset state size rt rn _ scalar]
  rcases valid with physical | rfl | rfl
  · simp only [view,physical,↓reduceDIte]
  · rfl
  · rfl

theorem load_data (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (index : Nat) (stable : SClean.Stability.Values index values)
    (holds : DataHolds values environment state) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (plain : plainMode mode) (scalar : size ≠ .q) (new : Variable → Addr)
    (meaning : rt.val ≠ 30 → new ⟨2,index,0⟩ =
      (state.mem.readLE (Arm64.address state (Recipe.reg rn) mode).1 size.bytes).setWidth 64) :
    DataHolds (update values rt.val (atom 2 index 0)) (SClean.Interpretation.extend environment index new)
      (Arm64.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) state) := by
  intro q valid
  rw [memory_load_view state size rt rn mode plain scalar q valid.1]
  unfold update
  by_cases hit : q = rt.val
  · subst q
    simp only [↓reduceIte]
    exact (SClean.Interpretation.new_eval environment index new 2 0 (by decide)).trans (meaning valid.2)
  · simp only [hit,↓reduceIte]
    exact (SClean.Interpretation.old_eval environment index new (values q) (stable q)).trans (holds q valid)

theorem preserve_environment (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (index : Nat) (stable : SClean.Stability.Values index values) (holds : DataHolds values environment state)
    (new : Variable → Addr) : DataHolds values (SClean.Interpretation.extend environment index new) state := by
  intro q valid
  exact (SClean.Interpretation.old_eval environment index new (values q) (stable q)).trans (holds q valid)

#print axioms load_data
end STune.Split.Control
