import S4Homes.Recipe.Contracts
import Validator.Lower.FragmentV1Alloc.EncodingProof
import Validator.Lower.FragmentV1.Simulation.Frames.Resolution

/-!
[inferred] Recover the configured symbolic stream from actual successful
compilation. The final encoder checks preserve intentions and node metadata;
no legacy LoweringCertificate or executing machine is assumed.
-- @ref LLP 0002.003#34-producers — derive exact symbolic evidence from the configured compiler.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false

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
  simp only [FragmentV1Alloc.secondPass_entry, FragmentV1Alloc.secondPass_instructions] at h
  obtain ⟨⟨instructions, words⟩, pass, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨encoded, _, pass⟩ := (bind_ok _ _ _).mp pass
  have same : instructions = resolved.instructions := (Prod.mk.inj (Except.ok.inj pass)).1.symm
  cases h
  exact ⟨same, rfl, rfl⟩

/-- Only the fields consumed by the generic row proofs are recovered here. -/
theorem compiled_symbolic {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static atomicWide p candidate image) :
    ∃ symbolic resolved,
      S4Homes.recipeProgram atomicWide p image.allocation = .ok symbolic ∧
      FragmentV1Alloc.resolveSymbolic p symbolic = .ok resolved ∧
      image.intentions = resolved.instructions ∧ image.nodes = resolved.nodes ∧ image.calls = resolved.calls := by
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
  have fields := layoutResolved_fields laidOut
  refine ⟨symbolic, resolved, ?_, resolution, ?_⟩
  · simpa only [h.allocationIdentity, configuredProgram, atomicWide, literalWide, nozeroWide] using lowered
  · simpa only [imageEq] using fields

theorem static_resolution {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static atomicWide p candidate image) :
    ∃ symbolic labels bytes all,
      S4Homes.recipeProgram atomicWide p image.allocation = .ok symbolic ∧
      FragmentV1Alloc.gatherLabels symbolic.items 0 {} = .ok (labels, bytes) ∧
      FragmentV1Alloc.resolveItems labels all symbolic.items 0 = .ok image.intentions ∧
      symbolic.nodes.mapM (FragmentV1Alloc.resolveNode labels) = .ok image.nodes ∧
      symbolic.calls.mapM (FragmentV1Alloc.resolveCall labels) = .ok image.calls := by
  obtain ⟨symbolic, resolved, lowered, run, instructions, nodes, calls⟩ := compiled_symbolic h
  unfold FragmentV1Alloc.resolveSymbolic at run
  obtain ⟨⟨labels, bytes⟩, gathered, run⟩ := (bind_ok _ _ _).mp run
  obtain ⟨pools, _, run⟩ := (bind_ok _ _ _).mp run
  obtain ⟨all, _, run⟩ := (bind_ok _ _ _).mp run
  obtain ⟨is, resolvedInstructions, run⟩ := (bind_ok _ _ _).mp run
  obtain ⟨ns, resolvedNodes, run⟩ := (bind_ok _ _ _).mp run
  obtain ⟨cs, resolvedCalls, run⟩ := (bind_ok _ _ _).mp run
  cases run
  exact ⟨symbolic, labels, bytes, all, lowered, gathered,
    by simpa only [instructions] using resolvedInstructions,
    by simpa only [nodes] using resolvedNodes, by simpa only [calls] using resolvedCalls⟩

#print axioms compiled_symbolic
#print axioms static_resolution
end Validator.Lower.FragmentV1.S4Homes.Recipe
