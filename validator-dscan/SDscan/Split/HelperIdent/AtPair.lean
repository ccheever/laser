import SDscan.Split.HelperIdent.AtSafety
import SDscan.Split.HelperIdent.AtHomes
import SDscan.Split.HelperIdent.IgnoredMemory
import SDscan.Split.HelperIdent.MemoryFootprints
import Validator.Showcase.BodyProof

/-! [inferred] Two actual byte-at calls agree on their result while their
private heaps may differ. The source result cell and every non-clobbered
register have explicit postconditions; caller memory and ghosts are framed.
-- @ref LLP 0002.003#34-producers — compose the unchanged scalar callee around differing private scan spills.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem source_common (run : Run 0) (k : Nat) (bound : k < run.a.n+64) :
    Contextual.Common run.a (run.a.source+BitVec.ofNat 64 k) := by
  refine ⟨Or.inl ⟨Contract.sourceRegion run.a,List.mem_cons_self,?_⟩,?_⟩
  · exact Hoare.CoreRules.region_offset_contains _ (Contract.source_noWrap run.a run.memory run.contract) k bound
  · intro offset member j jb equal
    have info := Contextual.ignored_bounds offset member
    apply source_frame_ne run k (offset+j) bound (by omega)
    exact equal

def atFinal (s : FragmentV1Machine.State) : FragmentV1Machine.State := Word.execute (atPath (atInside s.machine)) s

theorem at_inside_equal (source target : Arm64.State) (index : atIndex source = atIndex target) (capacity : atCapacity source = atCapacity target) :
    atInside source = atInside target := by simp only [atInside,index,capacity]

theorem at_separate_resource (run : Run 0) (s : FragmentV1Machine.State) (r : AtResources run.a s) :
    (atIndex s.machine).toNat < (atCapacity s.machine).toNat → ∀ j, j < 8 →
      atSource s.machine+atIndex s.machine ≠ s.machine.x 6+(2808#64)+BitVec.ofNat 64 j := by
  intro inside
  have yes : atInside s.machine = true := by simpa only [atInside,decide_eq_true_eq] using inside
  exact at_separate run s.machine r.base (r.source yes) r.capacity inside

theorem at_results_equal (run : Run 0) (source target : FragmentV1Machine.State)
    (left : AtResources run.a source) (right : AtResources run.a target)
    (index : atIndex source.machine = atIndex target.machine)
    (memory : SPromote.MemoryFrame.EqualOn (Contextual.Common run.a) source target) :
    atResult source.machine = atResult target.machine := by
  have cap : atCapacity source.machine = atCapacity target.machine := left.capacity.trans right.capacity.symm
  have insideEq := at_inside_equal source.machine target.machine index cap
  by_cases inside : (atIndex source.machine).toNat < (atCapacity source.machine).toNat
  · have targetInside : (atIndex target.machine).toNat < (atCapacity target.machine).toNat := by rw [←index,←cap]; exact inside
    have sourceYes : atInside source.machine = true := by simpa only [atInside,decide_eq_true_eq] using inside
    have targetYes : atInside target.machine = true := insideEq ▸ sourceYes
    have bound : (atIndex source.machine).toNat < run.a.n+64 := by
      rw [left.capacity,BitVec.toNat_ofNat,Nat.mod_eq_of_lt left.small] at inside
      exact inside
    have byte := (memory _ (source_common run (atIndex source.machine).toNat bound)).1
    rw [atResult,atResult,if_pos inside,if_pos targetInside,left.source sourceYes,right.source targetYes,←index,
      IdentStep.load_byte,IdentStep.load_byte]
    have address : run.a.source+atIndex source.machine = run.a.source+BitVec.ofNat 64 (atIndex source.machine).toNat := by
      rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rw [address,byte]
  · have targetOutside : ¬ (atIndex target.machine).toNat < (atCapacity target.machine).toNat := by rw [←index,←cap]; exact inside
    rw [atResult,atResult,if_neg inside,if_neg targetOutside]

theorem at_tail_result_initialized (a : EntryInput) (s : FragmentV1Machine.State) (base : s.machine.x 6 = a.frames) :
    SlotInitialized (Word.execute atTail s) (a.frames+(2288#64)) := by
  have split : atTail = atTailCopies.map Copy.instruction++atTail.drop 2 := by decide +kernel
  have saved := SPromote.CopySafety.spill_sequence_initializes a.frames s atTailCopies 10 (286 : Fin 3238)
    (by decide +kernel) base (by simp [atTailCopies])
  rw [split,Word.execute_append]
  intro byte bound
  exact Word.execute_initialized _ _ _ (saved byte bound)

theorem at_result_initialized (a : EntryInput) (s : FragmentV1Machine.State) (base : s.machine.x 6 = a.frames) :
    SlotInitialized (atFinal s) (a.frames+(2288#64)) := by
  rw [atFinal,atPath,Word.execute_append]
  apply at_tail_result_initialized a _
  exact (SClean.RegisterPath.execute _ 6 s (by cases atInside s.machine <;> decide +kernel)).trans base

theorem at_registers : ∀ inside : Bool, ∀ q : Fin 31, q.val ∉ Contextual.atClobbers →
    (atPath inside).all (SClean.RegisterPath.keeps q.val) = true := by decide +kernel

theorem at_ignored : ∀ inside : Bool, (atPath inside).all Contextual.storesIgnored = true := by decide +kernel

structure AtPairResult (run : Run 0) (source target : FragmentV1Machine.State) : Prop where
  sourceLocated : Word.Located SShape.shapedImage (atPath (atInside source.machine)) source
  targetLocated : Word.Located localImage (atPath (atInside target.machine)) target
  targetSafe : Word.Safe (atPath (atInside target.machine)) target
  sourcePC : (atFinal source).machine.pc = source.machine.x 30
  targetPC : (atFinal target).machine.pc = target.machine.x 30
  memory : SPromote.MemoryFrame.EqualOn (Contextual.Common run.a) (atFinal source) (atFinal target)
  cell : Contextual.CellPair run.a 2288 (atFinal source) (atFinal target)
  sourceRegisters : ∀ q : Fin 31, q.val ∉ Contextual.atClobbers → (atFinal source).machine.x q = source.machine.x q
  targetRegisters : ∀ q : Fin 31, q.val ∉ Contextual.atClobbers → (atFinal target).machine.x q = target.machine.x q

theorem at_pair (run : Run 0) (source target : FragmentV1Machine.State)
    (left : AtResources run.a source) (right : AtResources run.a target)
    (index : atIndex source.machine = atIndex target.machine)
    (memory : SPromote.MemoryFrame.EqualOn (Contextual.Common run.a) source target)
    (sourcePC : source.machine.pc = source.entry.input.imageBase+(5068#64))
    (targetPC : target.machine.pc = target.entry.input.imageBase+(5068#64)) : AtPairResult run source target := by
  have leftWrap : (source.machine.x 6).toNat+25904 ≤ 2^64 := by rw [left.base]; exact left.nowrap
  have rightWrap : (target.machine.x 6).toNat+25904 ≤ 2^64 := by rw [right.base]; exact right.nowrap
  have leftLocated := at_located SShape.shapedImage at_in_source SShape.DecodeFacts.instruction_count source leftWrap sourcePC
  have rightLocated := at_located localImage at_in_target local_instruction_count target rightWrap targetPC
  have leftSummary := at_summary source.machine leftWrap (at_separate_resource run source left)
  have rightSummary := at_summary target.machine rightWrap (at_separate_resource run target right)
  have value := at_results_equal run source target left right index memory
  refine ⟨leftLocated,rightLocated,at_safe run.a target right,?_,?_,?_,?_,?_,?_⟩
  · rw [atFinal,Word.execute_machine]; exact leftSummary.2.2
  · rw [atFinal,Word.execute_machine]; exact rightSummary.2.2
  · apply SPromote.MemoryFrame.pair_frame _ source target _ _ memory
    · exact Contextual.ignored_code run.a _ source left.base (at_ignored _) (source_reserved _ source leftLocated)
    · have sourceStyle := at_located SShape.shapedImage at_in_source SShape.DecodeFacts.instruction_count target rightWrap targetPC
      exact Contextual.ignored_code run.a _ target right.base (at_ignored _) (source_reserved _ target sourceStyle)
  · have l := (at_homes source.machine leftWrap (at_separate_resource run source left)).2.1
    have r := (at_homes target.machine rightWrap (at_separate_resource run target right)).2.1
    simp only [left.base,right.base] at l r
    refine ⟨?_,?_⟩
    · rw [atFinal,Word.execute_machine,atFinal,Word.execute_machine]
      exact l.trans (value.trans r.symm)
    · intro byte bound
      rw [at_result_initialized run.a source left.base byte bound,at_result_initialized run.a target right.base byte bound]
  · intro q member
    exact SClean.RegisterPath.execute _ q source (at_registers _ q member)
  · intro q member
    exact SClean.RegisterPath.execute _ q target (at_registers _ q member)

#print axioms at_pair
end SDscan.Split.HelperIdent
