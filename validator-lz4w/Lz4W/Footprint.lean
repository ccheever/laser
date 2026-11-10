import Lz4W.Image
import Validator.Arm64.Exec

-- @ref LLP 0010.002#2-choices — reuse Image.decoded_eq without changing statements.

/-! [inferred] Register footprints distinguish SP from the zero register.
Memory footprints are evaluated on the current state, including writeback.
[observed] The register case analysis follows the prototype audit, now checked
in the kernel over the exact decoded image rather than an IO audit alone.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — no SP/x18/x29 access; no callee-save writes.
-/
namespace Lz4W
open Validator
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

/-- [inferred] 31 denotes SP here; XZR has no footprint. -/
def gp (r : Arm64.Reg) (sp := false) : List Nat :=
  if r.toNat = 31 then (if sp then [31] else []) else [r.toNat]

def rhsRegs : Arm64.Operand → List Nat
  | .imm _ => []
  | .shifted r _ _ | .extended r _ _ => gp r

def addrRegs : Arm64.Address → List Nat
  | .reg r _ _ => gp r
  | _ => []

def wbRegs (r : Arm64.Reg) : Arm64.Address → List Nat
  | .pre _ | .post _ => gp r true
  | _ => []

def gpUse : Arm64.Instr → List Nat × List Nat
  | .addSub _ _ f d n o => (gp n true ++ rhsRegs o, gp d (!f))
  | .logical _ o _ d n rhs => (gp n ++ rhsRegs rhs, gp d (o != .ands))
  | .moveWide _ o d _ _ => (if o == .movk then gp d else [], gp d)
  | .bitfield _ _ d n _ _ | .bit _ _ d n => (gp n, gp d)
  | .shiftVar _ _ d n m => (gp n ++ gp m, gp d)
  | .multiply _ _ d n m a => (gp n ++ gp m ++ gp a, gp d)
  | .adr _ d _ => ([], gp d)
  | .branch l _ => ([], if l then [30] else [])
  | .branchCond _ _ => ([], [])
  | .compareBranch _ _ t _ | .testBranch _ t _ _ => (gp t, [])
  | .branchReg n _ => (gp n, [])
  | .condCompare _ _ n o _ _ => (gp n ++ rhsRegs o, [])
  | .select _ _ d n m _ => (gp n ++ gp m, gp d)
  | .memory l s t n a =>
    (gp n true ++ addrRegs a ++ (if l || s == .q then [] else gp t),
     wbRegs n a ++ (if l && s != .q then gp t else []))
  | .pair l _ t u n a =>
    (gp n true ++ addrRegs a ++ (if l then [] else gp t ++ gp u),
     wbRegs n a ++ (if l then gp t ++ gp u else []))
  | .literal v t _ => ([], if v then [] else gp t)
  | .vecDup _ n i => (if i.isSome then [] else gp n, [])
  | .vecToGP _ _ d _ _ => ([], gp d)
  | .vecIns _ _ n _ => (gp n, [])
  | _ => ([], [])

def vectorWrites : Arm64.Instr → List Nat
  | .memory true .q d _ _ | .literal true d _ => [d.toNat]
  | .vecMovi d .. | .vecDup d .. | .vecTbl d .. | .vecCompare _ d ..
  | .vecLogical _ d .. | .vecShift _ _ d .. | .vecShrn d ..
  | .vecReduce _ d .. | .vecIns _ d .. | .vecExt d .. => [d.toNat]
  | _ => []

def NoForbidden (i : Arm64.Instr) : Prop :=
  ∀ r ∈ (gpUse i).1 ++ (gpUse i).2, r ≠ 31 ∧ r ≠ 18 ∧ r ≠ 29

instance (i : Arm64.Instr) : Decidable (NoForbidden i) := by
  unfold NoForbidden; infer_instance

def controlSafe : Arm64.Instr → Bool
  | .branch true _ => false
  | .branchReg r ret => r == 30 && ret
  | _ => true

def StaticABI (i : Arm64.Instr) : Prop :=
  NoForbidden i ∧ (∀ r ∈ (gpUse i).2, r < 18) ∧
    (∀ r ∈ vectorWrites i, r < 8 ∨ 16 ≤ r) ∧ controlSafe i = true

instance (i : Arm64.Instr) : Decidable (StaticABI i) := by
  unfold StaticABI; infer_instance

theorem image_static : Image.instructions.all (fun i => decide (StaticABI i)) = true := by
  rw [← Image.table_eq]
  decide

structure Access where
  load : Bool
  addr : Addr
  bytes : Nat

def accesses (i : Arm64.Instr) (s : Arm64.State) : List Access :=
  match i with
  | .memory load size _ r mode => [⟨load, (Arm64.address s r mode).1, size.bytes⟩]
  | .literal vec _ off => [⟨true, s.pc + off, if vec then 16 else 8⟩]
  | .pair load w _ _ r mode =>
    let a := (Arm64.address s r mode).1
    [⟨load, a, w.bits / 8⟩, ⟨load, a + BitVec.ofNat 64 (w.bits / 8), w.bits / 8⟩]
  | _ => []

#print axioms image_static
end Lz4W
