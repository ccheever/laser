import Validator.Lower.FragmentV1.Simulation.Frames.Arguments
import Validator.Lower.FragmentV1.Simulation.Frames.ReadOnly

/-!
[inferred] ExpressionCorrect's byte frame protects every other function's
prepared arguments and this function's earlier return-result slots. These
facts follow from checked slot placement, without assuming a callee summary.
-- @ref LLP 0002.003#34-producers — retain argument and result stores across subsequent expression evaluation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Recipe
set_option backward.isDefEq.respectTransparency false

theorem getElemBang_mem (xs : List Nat) (k : Nat) (bound : k < xs.length) : xs[k]! ∈ xs := by
  simpa only [List.getElem!_eq_getElem?_getD, List.getElem?_eq_getElem bound, Option.getD_some] using
    List.getElem_mem bound

theorem temporary_is_slot (layout : FunctionFrame) (k : Nat) (bound : k < layout.temporaries.length) :
    layout.temporaries[k]! ∈ layout.slots := by
  have member := getElemBang_mem layout.temporaries k bound
  simp only [FunctionFrame.slots, List.mem_append, List.mem_cons, List.not_mem_nil, or_false]
  exact Or.inl (Or.inr member)

theorem result_is_slot (layout : FunctionFrame) (offset : Nat) (member : offset ∈ layout.results) :
    offset ∈ layout.slots := by
  simp only [FunctionFrame.slots, List.mem_append, List.mem_cons, List.not_mem_nil, or_false]
  exact Or.inl (Or.inl (Or.inr member))

theorem result_temporary_separate (p : Program) (candidate : AllocationCandidate)
    (valid : AllocationValid p candidate) (a : EntryInput)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (layout : FunctionFrame) (member : layout ∈ candidate.frames)
    (offset : Nat) (result : offset ∈ layout.results) (k : Nat) (bound : k < layout.temporaries.length) :
    SlotSeparate a.frames (layout.offset + offset) (layout.offset + layout.temporaries[k]!) := by
  have checked := (valid.2.2.1 layout member).2.2.2.2.2.2.1
  have shape : layout.slots =
      (layout.homes.map (·.offset) ++ layout.descriptors.flatMap (fun d => [d.baseOffset, d.lengthOffset]) ++ layout.results) ++
      (layout.temporaries ++ [layout.savedLink]) := by simp only [FunctionFrame.slots, List.append_assoc]
  rw [shape] at checked
  have separate := (List.pairwise_append.mp checked).2.2 offset
    (List.mem_append_right _ result) layout.temporaries[k]!
    (List.mem_append_left _ (getElemBang_mem layout.temporaries k bound))
  apply slot_separate a.frames p.entry.frameBytes _ _ noWrap
    (allocation_slot_bound p candidate valid layout member offset (result_is_slot layout offset result))
    (allocation_slot_bound p candidate valid layout member _ (temporary_is_slot layout k bound))
  rcases separate with before | after
  · exact Or.inl (by omega)
  · exact Or.inr (by omega)

theorem evaluation_preserves_slot (a : EntryInput) (ctx : Certificate.Context) (depth offset : Nat)
    (s t : FragmentV1Machine.State) (frame : EvaluationFrame a ctx depth s t)
    (separate : ∀ k, depth ≤ k → k < ctx.frame.temporaries.length →
      SlotSeparate a.frames offset (ctx.frame.offset + ctx.frame.temporaries[k]!)) :
    t.machine.mem.readLE (a.frames + BitVec.ofNat 64 offset) 8 =
      s.machine.mem.readLE (a.frames + BitVec.ofNat 64 offset) 8 ∧
    ∀ j, j < 8 → t.initialized (a.frames + BitVec.ofNat 64 offset + BitVec.ofNat 64 j) =
      s.initialized (a.frames + BitVec.ofNat 64 offset + BitVec.ofNat 64 j) := by
  have bytes (j : Nat) (hj : j < 8) := frame
    (a.frames + BitVec.ofNat 64 offset + BitVec.ofNat 64 j)
    (fun k low high i hi => separate k low high j hj i hi)
  exact ⟨Lower.readLE_congr _ _ _ _ (fun j hj => (bytes j hj).1), fun j hj => (bytes j hj).2⟩

theorem evaluation_preserves_other_frame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (ctx : Certificate.Context) (context : ContextAt p image ir ctx)
    (depth : Nat) (frame : EvaluationFrame a ctx depth s t)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (other : FunctionFrame) (member : other ∈ image.allocation.frames)
    (different : other.function ≠ ir.frame.function) (offset : Nat) (slot : offset ∈ other.slots) :
    t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (other.offset + offset)) 8 =
      s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (other.offset + offset)) 8 ∧
    ∀ j, j < 8 → t.initialized (a.frames + BitVec.ofNat 64 (other.offset + offset) + BitVec.ofNat 64 j) =
      s.initialized (a.frames + BitVec.ofNat 64 (other.offset + offset) + BitVec.ofNat 64 j) := by
  apply evaluation_preserves_slot a ctx depth (other.offset + offset) s t frame
  intro k _ bound
  apply allocation_slot_separate p image.allocation static.allocation a.frames noWrap
    other ctx.frame member context.2.2.2.2.1 ?_ offset _ slot (temporary_is_slot ctx.frame k bound)
  intro same
  exact different ((congrArg FunctionFrame.function same).trans context.2.2.2.2.2.1)

theorem evaluation_preserves_result (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (ctx : Certificate.Context) (context : ContextAt p image ir ctx)
    (depth : Nat) (frame : EvaluationFrame a ctx depth s t)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (offset : Nat) (member : offset ∈ ctx.frame.results) :
    t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (ctx.frame.offset + offset)) 8 =
      s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (ctx.frame.offset + offset)) 8 ∧
    ∀ j, j < 8 → t.initialized (a.frames + BitVec.ofNat 64 (ctx.frame.offset + offset) + BitVec.ofNat 64 j) =
      s.initialized (a.frames + BitVec.ofNat 64 (ctx.frame.offset + offset) + BitVec.ofNat 64 j) := by
  apply evaluation_preserves_slot a ctx depth (ctx.frame.offset + offset) s t frame
  intro k _ bound
  exact result_temporary_separate p image.allocation static.allocation a noWrap ctx.frame
    context.2.2.2.2.1 offset member k bound

theorem expression_preserves_prepared (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
    (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State) (ctx : Certificate.Context)
    (depth : Nat) (expr : Expr) (startByte endByte : Nat) (value : Value)
    (context : ContextAt p image ir ctx) (data : DataRel p image a ir s)
    (slice : ExpressionSlice image ctx depth expr startByte endByte)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 startByte)
    (evaluated : Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value)
    (other : FunctionFrame) (member : other ∈ image.allocation.frames)
    (different : other.function ≠ ir.frame.function) :
    ∃ t, Word.Segment image s t ∧ t.machine.pc = a.imageBase + BitVec.ofNat 64 endByte ∧
      t.machine.x 0 = valueBits value ∧ DataRel p image a ir t ∧
      ∀ offset ∈ other.slots,
        t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (other.offset + offset)) 8 =
          s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (other.offset + offset)) 8 ∧
        ∀ j, j < 8 → t.initialized (a.frames + BitVec.ofNat 64 (other.offset + offset) + BitVec.ofNat 64 j) =
          s.initialized (a.frames + BitVec.ofNat 64 (other.offset + offset) + BitVec.ofNat 64 j) := by
  obtain ⟨t, segment, pc, bits, related, frame, _⟩ := expressions a ir s ctx depth expr startByte endByte value
    context data slice pc evaluated
  obtain ⟨oldPC, original⟩ := data
  refine ⟨t, segment, pc, bits, related, ?_⟩
  intro offset slot
  exact evaluation_preserves_other_frame p candidate image static a ir s t ctx context depth frame
    original.artifactEntry.frameNoWrap other member different offset slot

#print axioms evaluation_preserves_other_frame
#print axioms evaluation_preserves_result
#print axioms expression_preserves_prepared

end Validator.Lower.FragmentV1.Simulation.Frames
