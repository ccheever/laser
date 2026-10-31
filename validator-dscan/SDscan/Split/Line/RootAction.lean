import SDscan.Split.Line.RootErase

/-! [inferred] Each exact-value transfer has at most one positive assignment;
all other GP outputs are erased. A source reference of 33 denotes zero.
-- @ref LLP 0002.003#34-producers — make each retained abstract value's semantic obligation explicit.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def rootRegisterRef (r : Reg) : Nat := if r.toNat < 31 then r.toNat else 33
def rootSourceMask (row : RootRow) (ref : Nat) : BitVec 4 := if ref = 33 then 8 else rootAt row ref
def rootSourceValue (a : EntryInput) (state : Arm64.State) (ref : Nat) : Addr :=
  if ref = 33 then 0 else rootValue a state ref

def rootAction (instruction : Instr) : Option (Nat × Nat) :=
  match instruction with
  | .memory load .x rt rn (.offset off) =>
    if rn.toNat = 6 && off = 18944 then
      if load then if rt.toNat < 31 then some (rt.toNat,31) else none
      else some (31,rootRegisterRef rt)
    else if rn.toNat = 6 && off = 19616 then
      if load then if rt.toNat < 31 then some (rt.toNat,32) else none
      else some (32,rootRegisterRef rt)
    else none
  | .logical .x64 .orr false rd 31 (.shifted rn .lsl 0) =>
    if rd.toNat < 31 then some (rd.toNat,rootRegisterRef rn) else none
  | .moveWide _ .movz rd value _ =>
    if value = 0 then if rd.toNat < 31 then some (rd.toNat,33) else none else none
  | _ => none

def rootApply (row : RootRow) (action : Option (Nat × Nat)) (source : RootRow) : RootRow :=
  match action with
  | none => row
  | some (slot,ref) => row.set! slot (rootSourceMask source ref)

theorem root_register_mask (row : RootRow) (r : Reg) :
    rootSourceMask row (rootRegisterRef r) = rootRead row r := by
  unfold rootSourceMask rootRegisterRef rootRead
  by_cases valid : r.toNat < 31
  · have different : r.toNat ≠ 33 := by omega
    simp only [valid,different,↓reduceIte]
  · simp only [valid,↓reduceIte]

theorem root_apply_ite (row source : RootRow) (p : Prop) [Decidable p]
    (yes no : Option (Nat × Nat)) : rootApply row (if p then yes else no) source =
      if p then rootApply row yes source else rootApply row no source := by
  split <;> rfl

theorem root_apply_none (row source : RootRow) : rootApply row none source = row := rfl

theorem root_apply_register (row source : RootRow) (slot : Nat) (r : Reg) :
    rootApply row (some (slot,rootRegisterRef r)) source = row.set! slot (rootRead source r) := by
  change row.set! slot (rootSourceMask source (rootRegisterRef r)) = _
  rw [root_register_mask]

theorem root_apply_31 (row source : RootRow) (slot : Nat) :
    rootApply row (some (slot,31)) source = row.set! slot (rootAt source 31) := rfl

theorem root_apply_32 (row source : RootRow) (slot : Nat) :
    rootApply row (some (slot,32)) source = row.set! slot (rootAt source 32) := rfl

theorem root_apply_zero (row source : RootRow) (slot : Nat) :
    rootApply row (some (slot,33)) source = row.set! slot 8 := rfl

theorem root_transfer_action (instruction : Instr) (row : RootRow) :
    rootTransfer instruction row = rootApply (rootErase row (effects instruction).2) (rootAction instruction) row := by
  unfold rootTransfer rootAction rootErase rootClear
  split <;> simp only [root_apply_ite,root_apply_none,root_apply_register,root_apply_31,
    root_apply_32,root_apply_zero,rootWrite]

end SDscan.Split.Line
