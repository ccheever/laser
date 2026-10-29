import SShape.Split.Safety.One

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport every ordinary memory access from its actual source permission and byte domain.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open STune.Split.Control (readByte)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem one_memory (run : Run) (i : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (normal : Normal i) (related : Related run i source target)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source i = .memory load size rt rn mode)
    (primitive : Monitor.Primitive run.a (Certificate.source i) source)
    (safe : ∀ event ∈ Lower.accesses (Certificate.source i) source.machine, AccessAllowed source event) :
    One run i source target := by
  have form := memory_form i bound load size rt rn mode actual
  let input : Fin 31 := ⟨rt.toNat,form.2.1⟩
  let base : Fin 31 := ⟨rn.toNat,by have := form.2.2.1; omega⟩
  have inputEq : rt = Recipe.reg input := SPromote.PrivateForm.register rt form.2.1
  have baseEq : rn = Recipe.reg base := SPromote.PrivateForm.register rn base.isLt
  rw [inputEq,baseEq] at actual
  have same : Checker.relocated i = Certificate.source i := by simp only [Checker.relocated,actual]
  have address := memory_address_equal run i source target bound related load size (Recipe.reg input) (Recipe.reg base) mode actual
  have heap := memory_heap run i source target bound related load size input base mode actual
    (by simpa only [actual] using primitive) (by simpa only [actual] using safe)
  have resultHeap : Heap run (Word.exec (Certificate.source i) source) (Word.exec (Checker.relocated i) target) := by
    simpa only [same,actual] using heap
  refine ⟨?_,resultHeap,?_⟩
  · rw [same,actual]
    apply STune.Split.Safety.memory_safe source target load size (Recipe.reg input) (Recipe.reg base)
      (Recipe.reg input) (Recipe.reg base) mode mode (related.heap.regions _ _ _) related.heap.ghosts address
    simpa only [actual] using safe
  · intro j nextBound pc
    have sourceSeq : Recipe.sequential (Certificate.source i) = true := by rw [actual]; rfl
    have targetSeq : Recipe.sequential (Checker.relocated i) = true := by rw [same]; exact sourceSeq
    have next := sequential_next run i j source target bound nextBound normal related sourceSeq targetSeq pc
    refine ⟨next.1,resultHeap,?_,pc,next.2⟩
    rw [same,actual]
    apply memory_values run i j source target bound next.1 related load size input base mode actual
    intro loaded ordinary
    have inputOrdinary : Recipe.reg input ≠ (30 : Reg) := by
      intro equal
      apply ordinary
      simpa only [Recipe.reg_toNat,show (30 : Reg).toNat = 30 from rfl] using congrArg BitVec.toNat equal
    have domain := primitive
    rw [actual] at domain
    simp only [Monitor.Primitive,if_neg inputOrdinary] at domain
    have bytes := STune.Split.Control.read_bytes (readByte run.a) source target related.heap.bytes
      (Arm64.address source.machine (Recipe.reg base) mode).1 size.bytes (domain.1 loaded)
    rw [←address]
    exact congrArg (BitVec.setWidth 64) bytes

end SShape.Split.Safety
