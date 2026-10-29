import STune.Split.Memory.LinkMemory
import STune.Split.Memory.Loads
import STune.Split.Memory.Boundary

/-!
[inferred] Store operands and load results are interpreted in the actual two
memories. The common name for a retained load is introduced only after its
real read equality has been established on the retained byte domain.
-- @ref LLP 0002.003#34-producers — close ordinary scalar memory operations independently of the row statement.
-/
namespace STune.Split.Memory.MemoryStep
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions SClean.Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem addresses (frame : Addr) (values : ScalarReplay.Pair) (environment : Environment)
    (source target : Arm64.State)
    (left : ScalarMeaning.Represents values.source environment frame source)
    (right : ScalarMeaning.Represents values.target environment frame target)
    (rn base : Reg) (offset : Addr) (mode : Address) (term : Term)
    (leftOrdinary : rn.toNat ≠ 30) (rightOrdinary : base.toNat ≠ 30)
    (indexOrdinary : ∀ r extension amount, mode = .reg r extension amount → r.toNat ≠ 30)
    (leftChecked : Symbolic.address rn (.offset offset) values.source = some term)
    (rightChecked : Symbolic.address base mode values.target = some term) :
    (Arm64.address source rn (.offset offset)).1 = (Arm64.address target base mode).1 :=
  (ScalarMeaning.address values.source environment frame source left rn (.offset offset) term leftOrdinary
    (by intros; contradiction) leftChecked).symm.trans
    (ScalarMeaning.address values.target environment frame target right base mode term rightOrdinary indexOrdinary rightChecked)

theorem store (run : Run) (source target : FragmentV1Machine.State) (values : ScalarReplay.Pair)
    (size : Size) (input rn other base : Reg) (offset : Addr) (mode : Address) (term : Term)
    (scalar : size ≠ .q) (modePlain : plain mode)
    (inputOrdinary : input.toNat ≠ 30) (otherOrdinary : other.toNat ≠ 30)
    (leftOrdinary : rn.toNat ≠ 30) (rightOrdinary : base.toNat ≠ 30)
    (indexOrdinary : ∀ r extension amount, mode = .reg r extension amount → r.toNat ≠ 30)
    (leftChecked : Symbolic.address rn (.offset offset) values.source = some term)
    (rightChecked : Symbolic.address base mode values.target = some term)
    (payload : SClean.Expressions.read values.source input = SClean.Expressions.read values.target other)
    (outside : ∀ i, i < size.bytes → OutsideLinks run.a.frames ((Arm64.address source.machine rn (.offset offset)).1+BitVec.ofNat 64 i))
    (bytes : Bytes.Related run.a source target) (links : Links.Related run source target)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values source.machine target.machine) :
    Bytes.Related run.a (Word.exec (.memory false size input rn (.offset offset)) source)
      (Word.exec (.memory false size other base mode) target) ∧
    Links.Related run (Word.exec (.memory false size input rn (.offset offset)) source)
      (Word.exec (.memory false size other base mode) target) ∧
    Boundary.Meaning run.a.frames run.a.imageBase values
      (Arm64.exec (.memory false size input rn (.offset offset)) source.machine)
      (Arm64.exec (.memory false size other base mode) target.machine) := by
  obtain ⟨environment,bases,left,right⟩ := meaning
  have address := addresses run.a.frames values environment source.machine target.machine left right rn base offset mode term
    leftOrdinary rightOrdinary indexOrdinary leftChecked rightChecked
  have value : source.machine.readX input = target.machine.readX other :=
    (ScalarMeaning.read values.source environment run.a.frames source.machine left input false inputOrdinary).symm.trans
      ((congrArg (fun term => term.eval environment) payload).trans
        (ScalarMeaning.read values.target environment run.a.frames target.machine right other false otherOrdinary))
  refine ⟨common_store (Bytes.Domain run.a) source target size input rn other base (.offset offset) mode scalar trivial modePlain address value bytes,?_,
    ⟨environment,bases,ScalarMeaning.store values.source environment run.a.frames source.machine left size input rn (.offset offset) scalar trivial,
      ScalarMeaning.store values.target environment run.a.frames target.machine right size other base mode scalar modePlain⟩⟩
  apply Links.outside run source target _ _ links
  · rw [store_state source.machine size input rn (.offset offset) scalar trivial]
  · rw [store_state target.machine size other base mode scalar modePlain]
  · intro location bytes stored
    simp only [stores_scalar,List.mem_singleton,Prod.mk.injEq] at stored
    rcases stored with ⟨rfl,rfl⟩
    exact outside
  · intro location bytes stored
    simp only [stores_scalar,List.mem_singleton,Prod.mk.injEq] at stored
    rcases stored with ⟨rfl,rfl⟩
    rw [←address]
    exact outside

theorem load_link_frame (frame : Addr) (state : Arm64.State) (size : Size) (destination : Fin 31)
    (base : Reg) (mode : Address) (scalar : size ≠ .q) (modePlain : plain mode) (ordinary : destination.val ≠ 30) :
    (Arm64.exec (.memory true size (Recipe.reg destination) base mode) state).x 30 = state.x 30 := by
  change SClean.Interpretation.view frame (Arm64.exec (.memory true size (Recipe.reg destination) base mode) state) 30 =
    SClean.Interpretation.view frame state 30
  rw [load_view frame state size destination base mode scalar modePlain]
  simp only [Ne.symm ordinary,↓reduceIte]

theorem load (run : Run) (source target : FragmentV1Machine.State) (values : ScalarReplay.Pair) (index : Nat)
    (size : Size) (destination other : Fin 31) (rn base : Reg) (offset : Addr) (mode : Address) (term : Term)
    (scalar : size ≠ .q) (modePlain : plain mode)
    (destinationOrdinary : destination.val ≠ 30) (otherOrdinary : other.val ≠ 30)
    (leftOrdinary : rn.toNat ≠ 30) (rightOrdinary : base.toNat ≠ 30)
    (indexOrdinary : ∀ r extension amount, mode = .reg r extension amount → r.toNat ≠ 30)
    (leftChecked : Symbolic.address rn (.offset offset) values.source = some term)
    (rightChecked : Symbolic.address base mode values.target = some term)
    (leftStable : Metadata.valuesStable index values.source = true)
    (rightStable : Metadata.valuesStable index values.target = true)
    (inside : ∀ i, i < size.bytes → Bytes.Domain run.a ((Arm64.address source.machine rn (.offset offset)).1+BitVec.ofNat 64 i))
    (bytes : Bytes.Related run.a source target) (links : Links.Related run source target)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values source.machine target.machine) :
    let result : ScalarReplay.Pair :=
      ⟨SClean.Symbolic.update values.source destination.val (SClean.Symbolic.atom 2 index 0),
       SClean.Symbolic.update values.target other.val (SClean.Symbolic.atom 2 index 0)⟩
    Bytes.Related run.a (Word.exec (.memory true size (Recipe.reg destination) rn (.offset offset)) source)
      (Word.exec (.memory true size (Recipe.reg other) base mode) target) ∧
    Links.Related run (Word.exec (.memory true size (Recipe.reg destination) rn (.offset offset)) source)
      (Word.exec (.memory true size (Recipe.reg other) base mode) target) ∧
    Boundary.Meaning run.a.frames run.a.imageBase result
      (Arm64.exec (.memory true size (Recipe.reg destination) rn (.offset offset)) source.machine)
      (Arm64.exec (.memory true size (Recipe.reg other) base mode) target.machine) := by
  obtain ⟨environment,bases,left,right⟩ := meaning
  have address := addresses run.a.frames values environment source.machine target.machine left right rn base offset mode term
    leftOrdinary rightOrdinary indexOrdinary leftChecked rightChecked
  have reads := actual_read (Bytes.Domain run.a) source target bytes _ _ size.bytes address inside
  have value : loadValue source.machine size rn (.offset offset) = loadValue target.machine size base mode :=
    congrArg (BitVec.setWidth 64) reads
  let new : Environment := fun _ => loadValue source.machine size rn (.offset offset)
  refine ⟨SPromote.MemoryFrame.pair_frame _ source target _ _ bytes
    (SPromote.MemoryFrame.no_stores _ _ source rfl) (SPromote.MemoryFrame.no_stores _ _ target rfl),?_,?_⟩
  · exact Links.no_stores run source target _ _ links
      (load_link_frame run.a.frames source.machine size destination rn (.offset offset) scalar trivial destinationOrdinary)
      (load_link_frame run.a.frames target.machine size other base mode scalar modePlain otherOrdinary) rfl rfl
  · refine ⟨extend environment index new,?_,
      ScalarMeaning.load values.source environment index (ScalarMeaning.values_stable index values.source leftStable)
        run.a.frames source.machine left size destination rn (.offset offset) scalar trivial new rfl,
      ScalarMeaning.load values.target environment index (ScalarMeaning.values_stable index values.target rightStable)
        run.a.frames target.machine right size other base mode scalar modePlain new value⟩
    change (Term.input ⟨3,0,0⟩).eval (extend environment index new) = run.a.imageBase
    rw [old_eval environment index new _ (input_stable index ⟨3,0,0⟩ (Or.inl (by decide)))]
    exact bases

#print axioms store
#print axioms load
end STune.Split.Memory.MemoryStep
