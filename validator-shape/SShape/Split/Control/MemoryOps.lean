import SShape.Split.Control.MemoryFacts

/-! [inferred] Actual memory loads/stores preserve flags and expose ordinary
GP updates. This is independent of permissions, which the safety row proves.
-- @ref LLP 0002.003#34-producers — actual scalar memory semantics for control replay.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem load_register (state : Arm64.State) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (plain : STune.Split.Control.plainMode mode) (scalar : size ≠ .q) (q : Fin 31) :
    (Arm64.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) state).x q =
      if q.val = rt.val then (state.mem.readLE (Arm64.address state (Recipe.reg rn) mode).1 size.bytes).setWidth 64 else state.x q := by
  simpa only [SClean.Expressions.view,q.isLt,↓reduceDIte] using
    STune.Split.Control.memory_load_view state size rt rn mode plain scalar q.val (Or.inl q.isLt)

 theorem store_register (state : Arm64.State) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (plain : STune.Split.Control.plainMode mode) (scalar : size ≠ .q) (q : Fin 31) :
    (Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) state).x q = state.x q := by
  simpa only [SClean.Expressions.view,q.isLt,↓reduceDIte] using
    STune.Split.Control.memory_store_view state size rt rn mode plain scalar q.val (Or.inl q.isLt)

 theorem memory_flags (state : Arm64.State) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (plain : STune.Split.Control.plainMode mode) :
    (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) state).flags = state.flags := by
  rw [STune.Split.Control.memory_plain state load size (Recipe.reg rt) (Recipe.reg rn) mode plain]
  cases load <;> cases size <;>
    simp [Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.State.writeX,Arm64.State.writeV,Recipe.reg_toNat,rt.isLt]

 theorem load_not_written (index : Nat) (ordinary : ordinary index = true) (size : Arm64.Size)
    (rt rn : Fin 31) (mode : Address)
    (actual : Certificate.source index = .memory true size (Recipe.reg rt) (Recipe.reg rn) mode)
    (q : Nat) (different : q ≠ rt.val) : q ∉ (actualEffects index).2 := by
  rw [ordinary_effects index ordinary,actual]
  simp [STune.Checker.effects,SPromote.Static.effects,SPromote.Static.normalize,SPromote.Static.destination,
    SPromote.Static.register,Recipe.reg_toNat,rt.isLt,SPromote.SummarySound.mem_ordered,different]

 theorem store_not_written (index : Nat) (ordinary : ordinary index = true) (size : Arm64.Size)
    (rt rn : Fin 31) (mode : Address)
    (actual : Certificate.source index = .memory false size (Recipe.reg rt) (Recipe.reg rn) mode)
    (q : Nat) (key : q < 34) : q ∉ (actualEffects index).2 := by
  rw [ordinary_effects index ordinary,actual]
  simp only [STune.Checker.effects,SPromote.Static.effects]
  cases size <;> cases mode <;>
    simp_all [SPromote.Static.normalize,SPromote.Static.destination,SPromote.SummarySound.mem_ordered,Recipe.reg_toNat]
  all_goals split <;> simp_all
  all_goals omega

end SShape.Split.Control
