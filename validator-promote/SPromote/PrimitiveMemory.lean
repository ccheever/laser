import SPromote.MemoryResources
import SPromote.AccessClass

/-!
[inferred] Extract the footprint of the actual scalar access from a source
primitive-scope witness. Direct frame instructions are handled separately.
-- @ref LLP 0002.003#118-s4-the-route — connect path-scope evidence to unchanged indirect memory cases.
-/
namespace SPromote.PrimitiveMemory
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem definition (frame code : Addr) (taken : List Nat) (source : FragmentV1Machine.State)
    (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr) (nonframe : rn.val ≠ 6) :
    AccessClass.Primitive frame code taken (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source =
      (∀ event ∈ Lower.accesses (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source.machine,
        AccessClass.Classified frame code taken event) := by
  rcases rn with ⟨rn,bound⟩
  match rn with
  | 0 => rfl
  | 1 => rfl
  | 2 => rfl
  | 3 => rfl
  | 4 => rfl
  | 5 => rfl
  | 6 => exact False.elim (nonframe rfl)
  | 7 => rfl
  | 8 => rfl
  | 9 => rfl
  | 10 => rfl
  | 11 => rfl
  | 12 => rfl
  | 13 => rfl
  | 14 => rfl
  | 15 => rfl
  | 16 => rfl
  | 17 => rfl
  | 18 => rfl
  | 19 => rfl
  | 20 => rfl
  | 21 => rfl
  | 22 => rfl
  | 23 => rfl
  | 24 => rfl
  | 25 => rfl
  | 26 => rfl
  | 27 => rfl
  | 28 => rfl
  | 29 => rfl
  | 30 => rfl
  | n+31 => omega

theorem classified (frame code : Addr) (taken : List Nat) (source : FragmentV1Machine.State)
    (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr) (nonframe : rn.val ≠ 6)
    (primitive : AccessClass.Primitive frame code taken (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source) :
    AccessClass.Classified frame code taken ⟨load,source.machine.x rn+offset,size.bytes⟩ := by
  rw [definition frame code taken source load size rt rn offset nonframe] at primitive
  apply primitive
  rw [MemoryResources.accesses]
  exact List.mem_cons_self

end SPromote.PrimitiveMemory
