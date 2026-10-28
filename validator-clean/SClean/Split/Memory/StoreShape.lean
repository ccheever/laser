import SClean.Split.Memory.Stores
import SPromote.TargetLookup

/-!
[inferred] Check the store schedule directly on both literal instruction
streams. This certificate separates the memory induction from scalar rewrites.
It grants no equality of the operands of an ordinary store.
-- @ref LLP 0002.003#34-producers — bind memory preservation to actual retained stores.
-/
namespace SClean.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def noStores : Arm64.Instr → Bool
  | .memory load .. | .pair load .. => load
  | _ => true

theorem noStores_sound (instruction : Arm64.Instr) (checked : noStores instruction = true)
    (state : Arm64.State) : Arm64.Conformance.stores instruction state = [] := by
  cases instruction with
  | memory load size rt rn mode | pair load width rt rt2 rn mode =>
    cases load <;> first | contradiction | rfl
  | _ => rfl

def storeShape (source : Arm64.Instr) (target : Option Arm64.Instr) : Bool :=
  if noStores source && target.toList.all noStores then true else
    match source,target with
    | .memory false size rt rn (.offset offset),some candidate =>
      decide (candidate = source) && decide (size ≠ .q) &&
      decide (rt.toNat < 31) && decide (rn.toNat < 31) &&
      (decide (rn.toNat = 6 ∧ size = .x ∧ offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904) ||
        decide (rn.toNat ≠ 6 ∧ rt.toNat ≠ 30))
    | _,_ => false

inductive StoreForm (source : Arm64.Instr) (target : Option Arm64.Instr) : Prop
  | silent (left : noStores source = true)
      (right : ∀ instruction ∈ target.toList, noStores instruction = true)
  | frame (input : Fin 31) (slot : Fin 3238)
      (left : source = .memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val))))
      (right : target = some source)
  | ordinary (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
      (scalar : size ≠ .q) (nonframe : base.val ≠ 6) (nonlink : input.val ≠ 30)
      (left : source = .memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset))
      (right : target = some source)

theorem storeShape_sound (source : Arm64.Instr) (target : Option Arm64.Instr)
    (checked : storeShape source target = true) : StoreForm source target := by
  unfold storeShape at checked
  split at checked
  · rename_i silent
    have both : noStores source = true ∧ target.toList.all noStores = true := by
      simpa only [Bool.and_eq_true] using silent
    exact .silent both.1 (List.all_eq_true.mp both.2)
  · split at checked
    · rename_i size rt rn offset candidate silent
      simp only [Bool.and_eq_true,Bool.or_eq_true,decide_eq_true_eq] at checked
      rcases checked with ⟨⟨⟨⟨same,scalar⟩,rtBound⟩,rnBound⟩,privateOrOrdinary⟩
      have rtEq : Recipe.reg (⟨rt.toNat,rtBound⟩ : Fin 31) = rt := by
        apply BitVec.eq_of_toNat_eq
        rw [Recipe.reg_toNat]
      have rnEq : Recipe.reg (⟨rn.toNat,rnBound⟩ : Fin 31) = rn := by
        apply BitVec.eq_of_toNat_eq
        rw [Recipe.reg_toNat]
      have targetSame : some candidate = some (.memory false size rt rn (.offset offset)) :=
        congrArg some same
      rcases privateOrOrdinary with frame | ordinary
      · rcases frame with ⟨baseEq,sizeEq,aligned,bounded⟩
        let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
        have offsetEq : BitVec.ofNat 64 (8*slot.val) = offset := by
          have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; omega
          rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
        have baseEq : rn = (6 : Arm64.Reg) := BitVec.eq_of_toNat_eq baseEq
        exact .frame ⟨rt.toNat,rtBound⟩ slot
          (by rw [sizeEq,rtEq,offsetEq,baseEq]) targetSame
      · exact .ordinary size ⟨rt.toNat,rtBound⟩ ⟨rn.toNat,rnBound⟩ offset scalar ordinary.1 ordinary.2
          (by rw [rtEq,rnEq]) targetSame
    · contradiction

def projectedAt (index : Nat) : Option Arm64.Instr :=
  if Position.kept index then some (Position.target (Position.point index)) else none

def storeChunk (chunk : Nat) : Bool :=
  (Array.range (min 64 (8985-64*chunk))).all fun offset =>
    storeShape (Position.source (64*chunk+offset)) (projectedAt (64*chunk+offset))

theorem located_source (source : FragmentV1Machine.State) (instruction : Arm64.Instr)
    (located : ∃ index, index < SPromote.promotedImage.intentions.length ∧
      SPromote.promotedImage.intentions[index]? = some instruction ∧
      source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*index)) :
    sourceIndex source < 8985 ∧ instruction = Position.source (sourceIndex source) := by
  obtain ⟨index,bound,actual,pc⟩ := located
  rw [SPromote.DecodeFacts.instruction_count] at bound
  rw [sourceIndex_of_pc source index bound pc]
  refine ⟨bound,?_⟩
  rw [Position.source,SPromote.TargetLookup.instruction index bound,actual]
  rfl

#print axioms storeShape_sound
end SClean.Split.Memory
