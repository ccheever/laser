import SClean.StoreInterpretation

/-!
[inferred] Expose reduced load/store checker equations outside a dependent
proof context. These equations are proved against the actual Symbolic.step;
they introduce no second accepted checker or trusted per-site fact.
-- @ref LLP 0002.003#34-producers — give generic proofs a stable interface to the checked memory cases.
-/
namespace SClean.SymbolicMemory
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def load (index : Nat) (size : Arm64.Size) (rt rn : Reg) (offset : Addr) (target : Option Instr) (values : Symbolic.Pair) : Option Symbolic.Pair :=
  if rn = 6 then Symbolic.pairedOrdinary (.memory true size rt rn (.offset offset)) target values else
    if rt.toNat < 31 ∧ rn.toNat < 31 ∧ size ≠ .q then
      match target with
      | none => some ⟨Symbolic.update values.source rt.toNat (Symbolic.atom 2 index 0),values.target⟩
      | some instruction => if instruction = .memory true size rt rn (.offset offset) then
          if Symbolic.same (values.source rn.toNat) (values.target rn.toNat) ||
            decide (size = .b) && decide (offset = 0) && Symbolic.poolAddress (values.source rn.toNat) (values.target rn.toNat) then
            some ⟨Symbolic.update values.source rt.toNat (Symbolic.atom 2 index 0),Symbolic.update values.target rt.toNat (Symbolic.atom 2 index 0)⟩ else none
        else none
    else none

def store (index : Nat) (after : List Nat) (size : Arm64.Size) (rt rn : Reg) (offset : Addr) (target : Option Instr) (values : Symbolic.Pair) : Option Symbolic.Pair :=
  if rn = 6 then Symbolic.pairedOrdinary (.memory false size rt rn (.offset offset)) target values else
    if rt.toNat < 31 ∧ rn.toNat < 31 ∧ size ≠ .q then
      match target with
      | none => none
      | some instruction => if instruction = .memory false size rt rn (.offset offset) then
          if Symbolic.same (values.source rn.toNat) (values.target rn.toNat) &&
            Symbolic.same (values.source rt.toNat) (values.target rt.toNat) &&
            after.all (fun q => if 100000 ≤ q then Symbolic.same (values.source q) (values.target q) else true) then
            some ⟨StoreInterpretation.reset false index after values.source,StoreInterpretation.reset true index after values.target⟩ else none
        else none
    else none

theorem load_eq (index : Nat) (after : List Nat) (size : Arm64.Size) (rt rn : Reg) (offset : Addr) (target : Option Instr) (values : Symbolic.Pair) :
    Symbolic.step index after (.memory true size rt rn (.offset offset)) target values = load index size rt rn offset target values := by
  cases target <;> simp [Symbolic.step,load]

theorem store_eq (index : Nat) (after : List Nat) (size : Arm64.Size) (rt rn : Reg) (offset : Addr) (target : Option Instr) (values : Symbolic.Pair) :
    Symbolic.step index after (.memory false size rt rn (.offset offset)) target values = store index after size rt rn offset target values := by
  cases target <;> simp [Symbolic.step,store] <;> rfl
end SClean.SymbolicMemory
