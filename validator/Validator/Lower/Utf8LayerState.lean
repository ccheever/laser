import Validator.Lower.Instructions
import Validator.Lower.Utf8Layout

/-!
[inferred] The vector view skips v8–v15. Scalar allocation and the shared vector
algebra reuse S1; these view lemmas permit arbitrary scratch at entry.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — register simulation.
-/
namespace Validator.Lower.Utf8Layer
open Showcase
set_option backward.isDefEq.respectTransparency false
abbrev xr := Utf8Layout.xr
abbrev vr := Utf8Layout.vr

def view (s : Arm64.State) : Showcase.State :=
  ⟨fun r => s.x ⟨r.val, by omega⟩, fun r => s.v (Utf8Program.physicalV r), s.mem⟩

@[simp] theorem xr_nat (r : XReg) : (xr r).toNat = r.val := Lower.xr_nat r
@[simp] theorem vr_nat (r : VReg) : (vr r).toNat = (Utf8Program.physicalV r).val := by
  simp [vr, Utf8Layout.vr, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (Utf8Program.physicalV r).isLt]

theorem physical_injective : Function.Injective Utf8Program.physicalV := by
  intro a b h
  have h := congrArg Fin.val h
  simp only [Utf8Program.physicalV] at h
  split at h <;> split at h <;> apply Fin.ext <;> omega

@[simp] theorem readX (s : Arm64.State) (r : XReg) (sp : Bool) :
    s.readX (xr r) sp = (view s).x r := by
  simp [Arm64.State.readX, view, show r.val < 31 by omega]
@[simp] theorem readV (s : Arm64.State) (r : VReg) : s.readV (vr r) = (view s).v r := by
  simp [Arm64.State.readV, view]
@[simp] theorem view_pc (s : Arm64.State) (pc : Addr) : view {s with pc := pc} = view s := rfl
@[simp] theorem view_flags (s : Arm64.State) (flags : Arm64.Flags) :
    view {s with flags := flags} = view s := rfl

@[simp] theorem writeX (s : Arm64.State) (r : XReg) (v : BitVec 64) (sp : Bool) :
    view (s.writeX (xr r) v sp) = (view s).setX r v := by
  simp only [Arm64.State.writeX, xr_nat, show r.val < 31 by omega, ↓reduceDIte,
    view, Showcase.State.setX]
  congr 1
  funext i
  simp [Fin.ext_iff]

@[simp] theorem writeV (s : Arm64.State) (r : VReg) (v : BitVec 128) :
    view (s.writeV (vr r) v) = (view s).setV r v := by
  simp only [Arm64.State.writeV, vr_nat, view, Showcase.State.setV]
  congr 1
  funext i
  have h : (Utf8Program.physicalV i).val = (Utf8Program.physicalV r).val ↔ i = r :=
    ⟨fun he => physical_injective (Fin.ext he), fun he => he ▸ rfl⟩
  simp [h]

@[simp] theorem operand_value (s : Arm64.State) (a : Showcase.Arg) :
    Arm64.operand s .x64 (Utf8Layout.operand a) = a.eval (view s) := by
  cases a <;> simp [Utf8Layout.operand, Arm64.operand, Arm64.shift, Arm64.State.read,
    Arm64.Width.bits, Showcase.Arg.eval, BitVec.shiftLeft_zero]

end Validator.Lower.Utf8Layer
