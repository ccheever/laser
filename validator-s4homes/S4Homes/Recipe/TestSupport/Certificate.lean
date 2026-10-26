import S4Homes.Recipe.TestSupport.Slices
import S4Homes.R3.TestSupport.EncoderSyntax
import S4Homes.R3.TestSupport.Certificate
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.TestSupport
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
open Simulation.Statements (bind_ok)

private theorem checkedImage_eq {p : Program} {raw image : Image}
    (h : Encode.checkedImage p raw = .ok image) : image = raw := by
  unfold Encode.checkedImage at h
  split at h <;> simp_all

private theorem layoutResolved_fields {p : Program} {candidate : AllocationCandidate}
    {resolved : FragmentV1Alloc.Resolved} {image : Image}
    (h : FragmentV1Alloc.layoutResolved p candidate resolved = .ok image) :
    image.intentions = resolved.instructions ∧ image.nodes = resolved.nodes ∧ image.calls = resolved.calls := by
  unfold FragmentV1Alloc.layoutResolved Encode.layoutRaw at h
  obtain ⟨⟨codeLabels, codeBytes⟩, _, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨pools, _, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨allLabels, _, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨entry, _, h⟩ := (bind_ok _ _ _).mp h
  simp only [R3.TestSupport.secondPass_entry, R3.TestSupport.secondPass_instructions] at h
  obtain ⟨⟨instructions, words⟩, pass, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨encoded, _, pass⟩ := (bind_ok _ _ _).mp pass
  have same : instructions = resolved.instructions := (Prod.mk.inj (Except.ok.inj pass)).1.symm
  cases h
  exact ⟨same, rfl, rfl⟩

private theorem layoutResolved_allocation {p : Program} {candidate : AllocationCandidate}
    {resolved : Resolved} {image : Image}
    (h : layoutResolved p candidate resolved = .ok image) : image.allocation = candidate := by
  unfold layoutResolved Encode.layoutRaw at h
  repeat (rw [bind_ok] at h; obtain ⟨_, _, h⟩ := h)
  cases h
  rfl

/-- Only the fields consumed by the generic row proofs are recovered here. -/
theorem compiled_layout {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) :
    ∃ symbolic resolved,
      S4Homes.recipeProgram atomicWide p image.allocation = .ok symbolic ∧
      FragmentV1Alloc.resolveSymbolic p symbolic = .ok resolved ∧
      FragmentV1Alloc.layoutResolved p image.allocation resolved = .ok image := by
  have run := h.compiled
  change Encode.compileWith FragmentV1Alloc.check (S4Homes.emitImage atomicWide) p candidate = .ok image at run
  unfold Encode.compileWith at run
  rw [h.valid] at run
  obtain ⟨_, _, run⟩ := (bind_ok _ _ _).mp run
  obtain ⟨emitted, emitRun, run⟩ := (bind_ok _ _ _).mp run
  have imageEq := checkedImage_eq run
  unfold S4Homes.emitImage at emitRun
  obtain ⟨raw, rawRun, checked⟩ := (bind_ok _ _ _).mp emitRun
  have emittedEq := checkedImage_eq checked
  subst emitted
  unfold S4Homes.emitImageRaw at rawRun
  cases entry : decide (EntryShape p) <;>
    cases lanes : p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) <;>
    cases prep : p.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) <;>
    simp only [entry, lanes, prep, Bool.not_true, Bool.not_false, Bool.false_eq_true,
      ite_true, ite_false, bind, Except.bind] at rawRun
  all_goals try { cases rawRun }
  obtain ⟨symbolic, lowered, laidOut⟩ := (bind_ok _ _ _).mp rawRun
  unfold FragmentV1Alloc.layoutSymbolic at laidOut
  obtain ⟨resolved, resolution, laidOut⟩ := (bind_ok _ _ _).mp laidOut
  have allocation := layoutResolved_allocation laidOut
  have rawEq : image = raw := by simpa only [← allocation] using imageEq
  refine ⟨symbolic, resolved, ?_, resolution, ?_⟩
  · simpa only [h.allocationIdentity, configuredProgram, atomicWide, literalWide, nozeroWide] using lowered
  · simpa only [rawEq, allocation] using laidOut

private theorem firstPass_bytes {items : List Item} {pc : Nat} {labels out : Encode.LabelMap} {finish : Nat}
    (h : Encode.firstPass items pc labels = .ok (out, finish)) :
    finish = pc + itemBytes items := by
  induction items generalizing pc labels with
  | nil => cases h; simp [itemBytes]
  | cons item items ih =>
    cases item with
    | label name =>
      rw [Encode.firstPass] at h
      obtain ⟨next, _, h⟩ := (bind_ok _ _ _).mp h
      exact ih h
    | instruction i | branch link target | branchCond cond target | compareBranch width nz reg target | adr reg target =>
      all_goals rw [Encode.firstPass] at h
      all_goals try (intro name impossible; cases impossible)
      all_goals split at h
      all_goals try contradiction
      all_goals have bytes := ih h
      all_goals simpa only [itemBytes, Nat.add_assoc, Nat.add_comm, Nat.add_left_comm] using bytes

private theorem layout_pools {p : Program} {candidate : AllocationCandidate}
    {resolved : Resolved} {image : Image}
    (h : layoutResolved p candidate resolved = .ok image) :
    ∃ pools, Encode.placePools p.constants (4*resolved.instructions.length) = .ok pools ∧
      image.poolOffsets = pools.offsets := by
  unfold layoutResolved Encode.layoutRaw at h
  obtain ⟨⟨codeLabels, codeBytes⟩, first, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨pools, placed, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨allLabels, _, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨entry, _, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨⟨instructions, words⟩, _, h⟩ := (bind_ok _ _ _).mp h
  have bytes : codeBytes = 4*resolved.instructions.length := by
    have bytes := firstPass_bytes first
    simp only [itemBytes, Nat.zero_add] at bytes
    have count : itemBytes (resolved.instructions.map Item.instruction) = 4*resolved.instructions.length := by
      induction resolved.instructions with
      | nil => rfl
      | cons i rest ih => simp [itemBytes, ih, Nat.mul_add, Nat.add_comm]
    exact bytes.trans count
  cases h
  exact ⟨pools, by simpa only [bytes] using placed, rfl⟩

theorem static_stream {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) :
    ∃ stream : R3.TestSupport.Stream image, recipeProgram atomicWide p image.allocation = .ok stream.symbolic := by
  obtain ⟨symbolic, resolved, lowered, resolution, layout⟩ := compiled_layout h
  have fields := layoutResolved_fields layout
  obtain ⟨finalPools, finalPlaced, poolOffsets⟩ := layout_pools layout
  unfold resolveSymbolic at resolution
  obtain ⟨⟨labels, bytes⟩, gathered, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨pools, placed, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨all, withPoolsRun, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨is, resolvedInstructions, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨ns, resolvedNodes, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨cs, resolvedCalls, resolution⟩ := (bind_ok _ _ _).mp resolution
  cases resolution
  have bytesEq : bytes = 4*is.length := by
    exact ((R3.TestSupport.gatherLabels_properties _ _ _ _ _ Std.TreeMap.Raw.WF.empty gathered).2.1).trans
      (by simpa only [Nat.zero_add] using R3.TestSupport.resolveItems_length _ _ _ _ _ resolvedInstructions)
  have poolsEq : finalPools = pools := Except.ok.inj (finalPlaced.symm.trans (by simpa only [bytesEq] using placed))
  refine ⟨⟨symbolic, labels, all, bytes, gathered, ?_, ?_, ?_, ?_⟩, lowered⟩
  · simpa only [poolOffsets, poolsEq] using withPoolsRun
  · simpa only [fields.1] using resolvedInstructions
  · simpa only [fields.2.1] using resolvedNodes
  · simpa only [fields.2.2] using resolvedCalls

theorem expressionSlice_of_certificate {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) (stream : R3.TestSupport.Stream image) (ctx : Context) (depth : Nat)
    (expr : Expr) (fresh : Nat) (output : BuildState) (before after : List Item)
    (he : (recipeExpression ctx depth expr).run {fresh} = .ok ((), output))
    (hs : stream.symbolic.items = before ++ output.items.reverse ++ after)
    (hc : R3.TestSupport.LocalBranches output.items.reverse)
    (hp : R3.TestSupport.PoolReferences output.items.reverse image.poolOffsets) :
    ExpressionSlice image ctx depth expr (itemBytes before)
      (itemBytes before + itemBytes output.items.reverse) := by
  apply expressionSlice_of_stream image ctx depth expr fresh output before after stream.labels
    stream.allLabels stream.endByte he
  · simpa only [← hs] using stream.gathered
  · exact stream.pools
  · simpa only [← hs] using stream.instructions
  · exact hc
  · exact hp
  · exact h.placement.2.1

#print axioms static_stream
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
