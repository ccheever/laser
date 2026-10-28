import SClean.Split.Control.RowLoads
import SClean.Split.Control.RowStores

/-!
[inferred] The successful indirect-memory checker selects exactly one of
the proved deleted-load, retained-load or common-store semantic cases.
-- @ref LLP 0002.003#34-producers — dispatch real memory rows from the authoritative symbolic step.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Demand.proposal Position.source Position.target Position.point Position.kept

theorem memory_bounds (index : Nat) (after : List Nat) (load : Bool) (size : Arm64.Size)
    (register base : Arm64.Reg) (offset : Addr) (target : Option Arm64.Instr) (values result : Symbolic.Pair)
    (nonframe : base ≠ 6)
    (checked : Symbolic.step index after (.memory load size register base (.offset offset)) target values = some result) :
    register.toNat < 31 ∧ base.toNat < 31 ∧ size ≠ .q := by
  dsimp only [Symbolic.step] at checked
  rw [if_neg nonframe] at checked
  split at checked
  · assumption
  · contradiction

theorem row_memory (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (result : Symbolic.Pair) (load : Bool) (size : Arm64.Size) (register base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (nonframe : base.val ≠ 6)
    (source : Position.source cursor.index = .memory load size (Recipe.reg register) (Recipe.reg base) (.offset offset))
    (checked : Symbolic.step cursor.index cursor.row.out (Position.source cursor.index) (selected cursor.index)
      (Tables.interpret cursor.before) = some result) : RawResult run cursor sources target result := by
  rw [source] at checked
  dsimp only [Symbolic.step] at checked
  rw [if_neg (reg_nonframe base nonframe)] at checked
  simp only [Recipe.reg_toNat,register.isLt,base.isLt,true_and,↓reduceIte] at checked
  rw [if_pos scalar] at checked
  cases selectedEq : selected cursor.index with
  | none =>
    rw [selectedEq] at checked
    cases load with
    | false => contradiction
    | true =>
      change some (Symbolic.Pair.mk
        (Symbolic.update (Tables.interpret cursor.before).source register.val (Symbolic.atom 2 cursor.index 0))
        (Tables.interpret cursor.before).target) = some result at checked
      have same := Option.some.inj checked
      subst result
      exact row_load_deleted run cursor sources target invariant size register base offset scalar nonframe source selectedEq
  | some candidate =>
    rw [selectedEq] at checked
    dsimp only at checked
    split at checked
    · rename_i sameInstruction
      subst candidate
      cases load with
      | true =>
        rw [if_pos rfl] at checked
        split at checked
        · rename_i readShape
          have reads : Symbolic.same ((Tables.interpret cursor.before).source base.val) ((Tables.interpret cursor.before).target base.val) = true ∨
              (size = .b ∧ offset = 0 ∧ Symbolic.poolAddress ((Tables.interpret cursor.before).source base.val) ((Tables.interpret cursor.before).target base.val) = true) := by
            rcases Bool.or_eq_true_iff.mp readShape with address | pool
            · exact Or.inl address
            · simp only [Bool.and_eq_true,Bool.true_and] at pool
              exact Or.inr ⟨of_decide_eq_true pool.1.1,of_decide_eq_true pool.1.2,pool.2⟩
          change some (Symbolic.Pair.mk
            (Symbolic.update (Tables.interpret cursor.before).source register.val (Symbolic.atom 2 cursor.index 0))
            (Symbolic.update (Tables.interpret cursor.before).target register.val (Symbolic.atom 2 cursor.index 0))) = some result at checked
          have same := Option.some.inj checked
          subst result
          exact row_load_retained run cursor sources target invariant size register base offset scalar nonframe source selectedEq reads
        · contradiction
      | false =>
        rw [if_neg (by decide : ¬false = true)] at checked
        split at checked
        · rename_i storeShape
          simp only [Bool.and_eq_true] at storeShape
          change some (Symbolic.Pair.mk
            (StoreInterpretation.reset false cursor.index cursor.row.out (Tables.interpret cursor.before).source)
            (StoreInterpretation.reset true cursor.index cursor.row.out (Tables.interpret cursor.before).target)) = some result at checked
          have same := Option.some.inj checked
          subst result
          exact row_store run cursor sources target invariant size register base offset scalar nonframe source selectedEq
            storeShape.1.1 storeShape.1.2 storeShape.2
        · contradiction
    · contradiction

theorem row_memory_untyped (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (result : Symbolic.Pair) (load : Bool) (size : Arm64.Size) (register base : Arm64.Reg) (offset : Addr)
    (nonframe : base ≠ 6)
    (source : Position.source cursor.index = .memory load size register base (.offset offset))
    (checked : Symbolic.step cursor.index cursor.row.out (Position.source cursor.index) (selected cursor.index)
      (Tables.interpret cursor.before) = some result) : RawResult run cursor sources target result := by
  have literal := checked
  rw [source] at literal
  obtain ⟨registerBound,baseBound,scalar⟩ := memory_bounds cursor.index cursor.row.out load size register base offset
    (selected cursor.index) _ result nonframe literal
  let rt : Fin 31 := ⟨register.toNat,registerBound⟩
  let rn : Fin 31 := ⟨base.toNat,baseBound⟩
  have rtEq : Recipe.reg rt = register := by apply BitVec.eq_of_toNat_eq; exact Recipe.reg_toNat rt
  have rnEq : Recipe.reg rn = base := by apply BitVec.eq_of_toNat_eq; exact Recipe.reg_toNat rn
  have rnNotFrame : rn.val ≠ 6 := by
    intro equal
    apply nonframe
    apply BitVec.eq_of_toNat_eq
    exact equal
  apply row_memory run cursor sources target invariant result load size rt rn offset scalar rnNotFrame
  · rw [rtEq,rnEq]; exact source
  · exact checked

#print axioms row_memory_untyped
#print axioms row_memory
end SClean.Split.Control
