import STune.Split.Control.Shape
import STune.Run

/-!
[inferred] Coordinate arithmetic is independent of scalar and memory
interpretation. Conditional predicates are supplied by actual guard semantics.
-- @ref LLP 0002.003#34-producers — transport executed PCs through the checked shrinking map.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] proposal bundle SClean.bundle

def optional (instruction : Option Instr) (target : FragmentV1Machine.State) : FragmentV1Machine.State :=
  match instruction with | none => target | some instruction => Word.exec instruction target

theorem optional_entry (instruction : Option Instr) (target : FragmentV1Machine.State) :
    (optional instruction target).entry = target.entry := by cases instruction <;> rfl

theorem selected_located (index : Nat) (bound : index < 6027) (target : FragmentV1Machine.State)
    (pc : target.machine.pc = target.entry.input.imageBase+BitVec.ofNat 64 (4*point index)) :
    Word.Located tunedImage (selected index).toList target := by
  unfold selected
  split
  · rename_i kept
    exact ⟨⟨point index,by rw [DecodeFacts.instruction_count]; exact Sound.target_bound index bound kept,
      Lookup.target _ (Sound.target_bound index bound kept),pc⟩,trivial⟩
  · trivial

theorem selected_kept (index : Nat) (instruction : Instr) (found : selected index = some instruction) :
    kept index = true := by
  unfold selected at found
  split at found
  · assumption
  · contradiction

theorem selected_removed (index : Nat) (found : selected index = none) : kept index = false := by
  unfold selected at found
  split at found
  · contradiction
  · exact Bool.eq_false_iff.mpr (by assumption)

theorem checked_control (index : Nat) (bound : index < 6027) : Checker.control index = true := by
  have checked := Sound.checked index bound
  simp only [Checker.check,Bool.and_eq_true] at checked
  exact checked.1.1.1.1.1.1.1.2

theorem selected_branch (index : Nat) (bound : index < 6027) (link : Bool) (offset : Addr)
    (actual : source index = .branch link offset) :
    selected index = some (.branch link (displacement index offset)) := by
  have checked := checked_control index bound
  unfold Checker.control at checked
  rw [actual] at checked
  cases chosen : selected index with
  | none => simp [chosen] at checked
  | some instruction =>
    rw [chosen] at checked
    dsimp only at checked
    cases instruction <;> simp only at checked <;> first | contradiction | skip
    rename_i other new
    have equal : link = other ∧ new = displacement index offset := of_decide_eq_true checked
    rcases equal with ⟨rfl,rfl⟩
    rfl

theorem relative_pc (base : Addr) (index : Nat) (offset : Addr)
    (shape : destinationShape index offset = true) :
    base+BitVec.ofNat 64 (4*point index)+displacement index offset =
      base+BitVec.ofNat 64 (4*point ((BitVec.ofNat 64 (4*index)+offset).toNat/4)) := by
  have bounds : (BitVec.ofNat 64 (4*index)+offset).toNat%4 = 0 ∧
      (BitVec.ofNat 64 (4*index)+offset).toNat < 24108 := of_decide_eq_true shape
  rw [Sound.relative]
  simp only [bytePoint,show (BitVec.ofNat 64 (4*index)+offset).toNat < 24108 from bounds.2,↓reduceIte,bounds.1,Nat.add_zero]

theorem source_destination (base : Addr) (index : Nat) (offset : Addr)
    (shape : destinationShape index offset = true) :
    base+BitVec.ofNat 64 (4*index)+offset =
      base+BitVec.ofNat 64 (4*((BitVec.ofNat 64 (4*index)+offset).toNat/4)) := by
  have bounds : (BitVec.ofNat 64 (4*index)+offset).toNat%4 = 0 ∧
      (BitVec.ofNat 64 (4*index)+offset).toNat < 24108 := of_decide_eq_true shape
  have arithmetic : 4*((BitVec.ofNat 64 (4*index)+offset).toNat/4) =
      (BitVec.ofNat 64 (4*index)+offset).toNat := by omega
  rw [arithmetic,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  bv_omega

theorem optional_execute (instruction : Option Instr) (target : FragmentV1Machine.State) :
    Word.execute instruction.toList target = optional instruction target := by cases instruction <;> rfl

#print axioms selected_located
#print axioms relative_pc
end STune.Split.Control
