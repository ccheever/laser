import STune.Split.Control.Scalars
import STune.Split.Control.MemoryOps
import SPromote.SummarySound

/-!
[inferred] Exact scalar execution preserves link and memory components when
the checked effect excludes LR. The data interpretation still covers dead GP
values independently on the two sides.
-- @ref LLP 0002.003#34-producers — lift scalar recipes using actual ISA effects.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem scalar_supported (instruction : Instr) (values next : Nat → Term)
    (checked : Symbolic.scalar instruction values = some next) : SPromote.PureSound.supported instruction = true := by
  rw [scalar_bridge] at checked
  unfold SClean.Symbolic.executeScalar at checked
  cases instruction <;> simp only [SClean.Scalar.compile] at checked <;> first | contradiction | rfl

theorem scalar_no_writeback (instruction : Instr) (supported : SPromote.PureSound.supported instruction = true) :
    SPromote.SummarySound.NoWriteback instruction := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | trivial

theorem scalar_no_stores (instruction : Instr) (supported : SPromote.PureSound.supported instruction = true)
    (state : Arm64.State) : Arm64.Conformance.stores instruction state = [] := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | rfl

theorem scalar_sequential (instruction : Instr) (supported : SPromote.PureSound.supported instruction = true) :
    Recipe.sequential instruction = true := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | rfl

theorem scalar_link (instruction : Instr) (summary : SPromote.Static.Effects)
    (supported : SPromote.PureSound.supported instruction = true)
    (effect : SPromote.Static.effects instruction = some summary) (absent : 30 ∉ summary.definitions)
    (state : Arm64.State) : (Arm64.exec instruction state).x 30 = state.x 30 :=
  SPromote.SummarySound.register_frame instruction summary effect (scalar_no_writeback instruction supported) state 30 absent

theorem memory_link (state : Arm64.State) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (plain : plainMode mode) (scalar : size ≠ .q) (ordinary : load = true → rt.val ≠ 30) :
    (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) state).x 30 = state.x 30 := by
  cases load with
  | false => exact memory_store_view state size rt rn mode plain scalar 30 (Or.inl (by decide))
  | true =>
    have register : (30 : Fin 31) = ⟨30,by decide⟩ := by decide
    rw [register]
    have value := memory_load_view state size rt rn mode plain scalar 30 (Or.inl (by decide))
    simpa only [show (30 : Nat) ≠ rt.val from (ordinary rfl).symm,↓reduceIte,view,show (30 : Nat) < 31 by decide,↓reduceDIte] using value

theorem view_write_data (state : Arm64.State) (rd : Reg) (value : Addr) (q : Nat) (valid : dataLocation q) :
    view (state.writeX rd value) q = if q = rd.toNat ∧ rd.toNat < 31 then value else view state q := by
  rcases valid.1 with physical | rfl | rfl
  · simp only [view,physical,↓reduceDIte,Arm64.State.writeX]
    by_cases written : rd.toNat < 31
    · simp only [written,↓reduceDIte]
      by_cases same : q = rd.toNat
      · subst q
        simp
      · have different : (⟨q,physical⟩ : Fin 31) ≠ ⟨rd.toNat,written⟩ := by intro equal; exact same (congrArg Fin.val equal)
        simp [same,different]
    · simp [written]
  · by_cases written : rd.toNat < 31 <;>
      simp [view,Arm64.State.writeX,written,show (32 : Nat) ≠ rd.toNat by have := rd.isLt; omega]
  · by_cases written : rd.toNat < 31 <;>
      simp [view,Arm64.State.writeX,written,show (33 : Nat) ≠ rd.toNat by have := rd.isLt; omega]

theorem branch_data_view (state : Arm64.State) (link : Bool) (off : Addr) (q : Nat) (valid : dataLocation q) :
    view (Arm64.exec (.branch link off) state) q = view state q := by
  cases link with
  | false => rfl
  | true =>
    change view (state.writeX 30 (state.pc+4)) q = view state q
    rw [view_write_data state 30 (state.pc+4) q valid]
    simp [valid.2]

theorem update_link_data (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (value : Term) (holds : DataHolds values environment state) :
    DataHolds (update values 30 value) environment state := by
  intro q valid
  simpa only [update,valid.2,↓reduceIte] using holds q valid

end STune.Split.Control
