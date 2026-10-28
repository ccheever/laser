import SPromote.CopyRegisters

/-!
[inferred] Offset-addressed scalar memory instructions preserve SP, vectors,
flags and every register they do not load.
-- @ref LLP 0002.003#118-s4-the-route — share real memory instruction framing across source and target.
-/
namespace SPromote.MemoryResources
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem frame (state : Arm64.State) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr) (scalar : size ≠ .q) :
    (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) state).sp = state.sp ∧
    (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) state).v = state.v ∧
    (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) state).flags = state.flags := by
  cases load with
  | false => rw [Recipe.store_offset _ _ _ _ _ scalar]; exact ⟨rfl,rfl,rfl⟩
  | true =>
    rw [Recipe.load_offset _ _ _ _ _ scalar]
    simp [Arm64.State.writeX,rt.isLt]

theorem register (state : Arm64.State) (load : Bool) (size : Arm64.Size) (rt rn register : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (avoids : load = true → rt ≠ register) :
    (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) state).x register = state.x register := by
  cases load with
  | false => rw [Recipe.store_offset _ _ _ _ _ scalar]
  | true =>
    rw [Recipe.load_offset _ _ _ _ _ scalar]
    exact Recipe.write_reg_other state rt register _ (Ne.symm (avoids rfl))

theorem stores (source target : Arm64.State) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (address : source.x rn = target.x rn) :
    Arm64.Conformance.stores (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source =
      Arm64.Conformance.stores (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) target := by
  cases load with
  | false => simp only [Arm64.Conformance.stores,Arm64.address,Recipe.read_reg,address]
  | true => rfl

theorem accesses (state : Arm64.State) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr) :
    Lower.accesses (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) state =
      [⟨load,state.x rn+offset,size.bytes⟩] := by
  simp only [Lower.accesses,Arm64.address,Recipe.read_reg]

end SPromote.MemoryResources
