import SPromote.MemoryPlacement
import SPromote.OriginMemory
import SPromote.MemoryResources
import SPromote.Advance

/-!
[inferred] A classified unchanged indirect memory instruction preserves the
complete promotion boundary, including ordinary values and relocated origins.
-- @ref LLP 0002.003#118-s4-the-route — compose actual indirect accesses with checked placement and frame resources.
-/
namespace SPromote.MemoryBoundary
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem execute (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (position : Nat) (row : Context.Row) (raw : Static.Row)
    (rowAt : Context.rowAt context index = row) (rowContext : row.context = context)
    (valid : Checked.RowValid position row (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30) (scalar : size ≠ .q)
    (noBase : load = true → rt ≠ 6) (no18 : load = true → rt ≠ 18) (no29 : load = true → rt ≠ 29)
    (rawShape : Static.effects (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) = some ⟨raw.uses,raw.definitions⟩)
    (constantEdge : Abstract.edgeCheck (Abstract.atIndex index) raw (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) (index+1) = true)
    (linkEdge : Links.edgeCheck (Links.atRow context index) row (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) = true)
    (names : (Links.atRow context index).known.all (fun pair => OriginShape.allowed pair.1) = true)
    (next : (context,index+1) ∈ row.successors) (point : Target.point (index+1) = Target.point index+1)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target)
    (classified : AccessClass.Classified frame code Context.proposal.taken ⟨load,source.machine.x rn+offset,size.bytes⟩) :
    Boundary.Related frame code host context (index+1)
      (Word.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source)
      (Word.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) target) := by
  let instruction := Arm64.Instr.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)
  have facts : source.machine.x rn = target.machine.x rn ∧
      (load = false → source.machine.x rt = target.machine.x rt) ∧
      Placement.Related (Context.plan context) row.out
        (WordView.view 3238 frame (Arm64.exec instruction source.machine))
        (WordView.view 3238 frame (Arm64.exec instruction target.machine)) := by
    cases load with
    | false =>
      have step := MemoryPlacement.store frame code host context index position source target row size rt rn offset
        rowAt rowContext nonframe ordinary scalar valid nowrap related classified
      exact ⟨step.1,fun _ => step.2.1,step.2.2⟩
    | true =>
      have step := MemoryPlacement.load frame code host context index position source target row size rt rn offset
        rowAt rowContext nonframe ordinary scalar valid related classified
      exact ⟨step.1,by intro impossible; contradiction,step.2⟩
  have sourceScope := ProtectedMemory.classified frame code ⟨load,source.machine.x rn+offset,size.bytes⟩ nowrap classified
  have targetScope : Scope.Outside frame Context.links (target.machine.x rn+offset) size.bytes := by rw [←facts.1]; exact sourceScope
  have origins (values : Nat → Addr) (state : Arm64.State)
      (outside : Scope.Outside frame Context.links (state.x rn+offset) size.bytes)
      (holds : Links.Holds values frame (Links.atRow context index) state) :
      ∀ location tag, Links.after (Links.atRow context index) row instruction location = some tag →
        Links.view frame (Arm64.exec instruction state) location = values tag := by
    have kept : Links.Holds values frame (Links.atRow context index) (Arm64.exec instruction state) := by
      cases load with
      | false => exact OriginMemory.store values frame _ state size rt rn offset scalar names outside holds
      | true => exact OriginMemory.load values frame _ state size rt rn offset scalar ordinary names holds
    intro location tag known
    rw [OriginMemory.after _ _ load size rt rn offset ordinary] at known
    exact kept location tag known
  have left := MemoryResources.frame source.machine load size rt rn offset scalar
  have right := MemoryResources.frame target.machine load size rt rn offset scalar
  have memory : MemoryFrame.EqualOn (Boundary.DataByte frame code) (Word.exec instruction source) (Word.exec instruction target) := by
    cases load with
    | false =>
      exact MemoryFrame.common_store _ source target size rt rn offset scalar facts.1 (facts.2.1 rfl)
        (fun address member => ⟨related.memory address member,related.initialized address member⟩)
    | true =>
      exact MemoryFrame.pair_frame _ source target _ _
        (fun address member => ⟨related.memory address member,related.initialized address member⟩)
        (MemoryFrame.no_stores _ _ source rfl) (MemoryFrame.no_stores _ _ target rfl)
  apply Advance.execute frame code host context index (index+1) source target instruction [instruction] position row raw
    valid rowContext related rawShape (by trivial) constantEdge linkEdge next
  · change source.machine.pc+4 = _
    rw [related.sourcePC]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  · change target.machine.pc+4 = _
    rw [related.targetPC,point]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  · exact facts.2.2
  · exact (MemoryResources.register source.machine load size rt rn 6 offset scalar noBase).trans related.sourceBase
  · exact (MemoryResources.register target.machine load size rt rn 6 offset scalar noBase).trans related.targetBase
  · exact left.1.trans (related.stack.trans right.1.symm)
  · exact left.2.1.trans (related.vectors.trans right.2.1.symm)
  · exact ⟨(MemoryResources.register source.machine load size rt rn 18 offset scalar no18).trans
      (related.reserved.1.trans (MemoryResources.register target.machine load size rt rn 18 offset scalar no18).symm),
      (MemoryResources.register source.machine load size rt rn 29 offset scalar no29).trans
      (related.reserved.2.trans (MemoryResources.register target.machine load size rt rn 29 offset scalar no29).symm)⟩
  · exact memory
  · exact Initialization.common_writes _ source target instruction instruction
      (MemoryResources.stores source.machine target.machine load size rt rn offset facts.1)
      (Initialization.retained_of_slots frame source target related.retainedInit)
  · exact origins _ source.machine sourceScope related.sourceLinks
  · exact origins _ target.machine targetScope related.targetLinks

#print axioms execute
end SPromote.MemoryBoundary
