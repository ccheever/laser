import Layout.Dscan.SlicePR.Domain
import SDscan.Split.Bridge.SliceP.Public

/-! [inferred] The stronger native monitor also supplies the existing replay policy.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep the old simulation and the new monitor on the same emitted path.
-/
namespace Layout.Dscan.SlicePR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Bridge
set_option autoImplicit false
set_option Elab.async false

theorem native_public (old : SShape.Run) (slots : List Nat) (i : Instr) (s : FragmentV1Machine.State)
    (native : NativeFootprint old.a slots i s) : Footprint old.a slots i s := by
  refine ⟨?_,native.stores⟩
  intro event member load byte small
  exact SliceP.ordinary_public old _ (native.reads event member load byte small).1

theorem native_public_path (old : SShape.Run) (slots : List Nat) (code : List Instr)
    (s : FragmentV1Machine.State) (native : PolicyPath (NativeFootprint old.a slots) code s) :
    PolicyPath (Footprint old.a slots) code s := by
  induction code generalizing s with
  | nil => trivial
  | cons i rest ih => exact ⟨native_public old slots i s native.1,ih _ native.2⟩

end Layout.Dscan.SlicePR
