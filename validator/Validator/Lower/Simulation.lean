import Validator.Arm64.Exec
import Validator.Showcase.FragmentLemmas

/-!
[inferred] Reusable layer: the first 24 scalar/vector locals use identity register
allocation. x24/v24 are reserved temporaries; flags are unobserved fragment state.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — explicit ABI simulation.
-/
namespace Validator.Lower

def xr (r : Showcase.XReg) : Arm64.Reg := BitVec.ofNat 5 r.val
def vr (r : Showcase.VReg) : Arm64.Reg := BitVec.ofNat 5 r.val

def view (s : Arm64.State) : Showcase.State :=
  ⟨fun r => s.x ⟨r.val, by omega⟩, fun r => s.v ⟨r.val, by omega⟩, s.mem⟩

/-- [inferred] `point` is a byte offset in the image, not a dynamic instruction count. -/
def Related (code : Addr) (point : Nat) (f : Showcase.State) (a : Arm64.State) : Prop :=
  view a = f ∧ a.pc = code + BitVec.ofNat 64 point

def execList (is : List Arm64.Instr) (s : Arm64.State) : Arm64.State := is.foldl (fun t i => Arm64.exec i t) s

@[simp] theorem xr_nat (r : Showcase.XReg) : (xr r).toNat = r.val := by
  simp [xr, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (show r.val < 32 by omega)]
@[simp] theorem vr_nat (r : Showcase.VReg) : (vr r).toNat = r.val := xr_nat r
@[simp] theorem readX (s : Arm64.State) (r : Showcase.XReg) (sp : Bool) :
    s.readX (xr r) sp = (view s).x r := by
  simp [Arm64.State.readX, view, show r.val < 31 by omega]
@[simp] theorem readV (s : Arm64.State) (r : Showcase.VReg) : s.readV (vr r) = (view s).v r := by
  simp [Arm64.State.readV, view]
@[simp] theorem readX_pc (s : Arm64.State) (pc : Addr) (r : Arm64.Reg) (sp : Bool) :
    ({s with pc := pc} : Arm64.State).readX r sp = s.readX r sp := rfl
@[simp] theorem readV_pc (s : Arm64.State) (pc : Addr) (r : Arm64.Reg) :
    ({s with pc := pc} : Arm64.State).readV r = s.readV r := rfl
@[simp] theorem view_pc (s : Arm64.State) (pc : Addr) : view {s with pc := pc} = view s := rfl
@[simp] theorem view_flags (s : Arm64.State) (flags : Arm64.Flags) : view {s with flags := flags} = view s := rfl

@[simp] theorem writeX (s : Arm64.State) (r : Showcase.XReg) (v : BitVec 64) (sp : Bool) :
    view (s.writeX (xr r) v sp) = (view s).setX r v := by
  simp only [Arm64.State.writeX, xr_nat, show r.val < 31 by omega, ↓reduceDIte, view, Showcase.State.setX]
  congr 1
  funext i
  simp [Fin.ext_iff]
@[simp] theorem writeV (s : Arm64.State) (r : Showcase.VReg) (v : BitVec 128) :
    view (s.writeV (vr r) v) = (view s).setV r v := by
  simp only [Arm64.State.writeV, vr_nat, view, Showcase.State.setV]
  congr 1
  funext i
  simp [Fin.ext_iff]

@[simp] theorem scratchX (s : Arm64.State) (v : BitVec 64) : view (s.writeX 24#5 v) = view s := by
  simp [Arm64.State.writeX, view]
  congr 1
  funext i
  simp [show i.val ≠ 24 by omega]
@[simp] theorem scratchV (s : Arm64.State) (v : BitVec 128) : view (s.writeV 24#5 v) = view s := by
  simp only [Arm64.State.writeV, view]; congr 1
  funext i
  simp [show i.val ≠ 24 by omega]

@[simp] theorem execList_nil (s : Arm64.State) : execList [] s = s := rfl
@[simp] theorem execList_cons (i : Arm64.Instr) (is : List Arm64.Instr) (s : Arm64.State) :
    execList (i::is) s = execList is (Arm64.exec i s) := rfl
@[simp] theorem execList_append (xs ys : List Arm64.Instr) (s : Arm64.State) :
    execList (xs ++ ys) s = execList ys (execList xs s) := List.foldl_append

/-- [inferred] The fetch obligation is checked on the evolving state, so stores
cannot silently invalidate a later instruction. Fetch.framed_fetches discharges
it from placement and byte frames. -/
def Fetches : List Arm64.Instr → Arm64.State → Prop
  | [], _ => True
  | i::is, s => Arm64.decode (s.mem.readLE s.pc 4) = some i ∧ Fetches is (Arm64.exec i s)

theorem run_of_fetches (is : List Arm64.Instr) (s : Arm64.State) (h : Fetches is s) :
    Arm64.run is.length s = some (execList is s) := by
  induction is generalizing s with
  | nil => rfl
  | cons i is ih =>
    rcases h with ⟨hd, ht⟩
    simpa [Arm64.run, Arm64.step, hd] using ih (Arm64.exec i s) ht

#print axioms xr_nat
#print axioms vr_nat
#print axioms readX
#print axioms readV
#print axioms view_pc
#print axioms view_flags
#print axioms writeX
#print axioms writeV
#print axioms scratchX
#print axioms scratchV
#print axioms execList_nil
#print axioms execList_cons
#print axioms execList_append
#print axioms run_of_fetches
end Validator.Lower
