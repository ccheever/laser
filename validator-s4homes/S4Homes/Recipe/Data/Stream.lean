import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Resolver

/-!
[observed] Syntax port of `S4Homes/R3/Data/Stream.lean` to the atomic recipe builder.

[inferred] The configured compiler resolves pools twice, once symbolically and
once while encoding concrete instructions. Both starts are the same code
extent, so the stream uses the image's actual pool offsets.
-- @ref LLP 0002.003#34-producers — recover the complete actual configured stream.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

private theorem checkedImage_eq {p : Program} {raw image : Image}
    (h : Encode.checkedImage p raw = .ok image) : image = raw := by
  unfold Encode.checkedImage at h
  split at h <;> simp_all

private theorem firstPass_length (instructions : List Arm64.Instr) (pc : Nat)
    (labels out : Encode.LabelMap) (finish : Nat)
    (h : Encode.firstPass (instructions.map Encode.Item.instruction) pc labels = .ok (out, finish)) :
    finish = pc+4*instructions.length := by
  induction instructions generalizing pc labels with
  | nil => cases h; simp
  | cons i instructions ih =>
    simp only [List.map_cons, Encode.firstPass] at h
    split at h
    · have result := ih (pc+4) labels h
      simp only [List.length_cons]
      omega
    · cases h

private theorem layoutResolved_pools {p : Program} {candidate : AllocationCandidate}
    {resolved : Resolved} {image : Image} (h : layoutResolved p candidate resolved = .ok image) :
    ∃ pools, Encode.placePools p.constants (4*resolved.instructions.length) = .ok pools ∧
      image.poolOffsets = pools.offsets := by
  unfold layoutResolved Encode.layoutRaw at h
  obtain ⟨⟨labels, bytes⟩, first, h⟩ := (bind_ok _ _ _).mp h
  have length := firstPass_length resolved.instructions 0 [(functionLabel p.entry.function, 0)] labels bytes
    (by simpa only [firstPass_entry] using first)
  simp only [Nat.zero_add] at length
  obtain ⟨pools, placed, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨all, _, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨entry, _, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨⟨instructions, code⟩, _, h⟩ := (bind_ok _ _ _).mp h
  cases h
  exact ⟨pools, by simpa only [length] using placed, rfl⟩

theorem static_stream {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static atomicWide p candidate image) :
    ∃ stream : Stream image, recipeProgram atomicWide p image.allocation = .ok stream.symbolic := by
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
  unfold layoutSymbolic at laidOut
  obtain ⟨resolved, resolution, layoutRun⟩ := (bind_ok _ _ _).mp laidOut
  obtain ⟨actualPools, actualPlaced, imagePools⟩ := layoutResolved_pools layoutRun
  unfold resolveSymbolic at resolution
  obtain ⟨⟨labels, bytes⟩, gathered, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨pools, placed, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨all, pooled, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨instructions, instructionsRun, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨nodes, nodesRun, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨calls, callsRun, resolution⟩ := (bind_ok _ _ _).mp resolution
  cases resolution
  have codeExtent : bytes = 4*instructions.length := by
    have gatheredExtent := (gatherLabels_properties _ _ _ _ _ Std.TreeMap.Raw.WF.empty gathered).2.1
    simpa only [Nat.zero_add, resolveItems_length _ _ _ _ _ instructionsRun] using gatheredExtent
  have placed' : Encode.placePools p.constants (4*instructions.length) = .ok pools := by
    simpa only [codeExtent] using placed
  have samePools : pools = actualPools := Except.ok.inj (placed'.symm.trans actualPlaced)
  have fields := compiled_symbolic h
  obtain ⟨other, otherResolved, otherLowered, otherResolution, intentions, nodeFields, callFields⟩ := fields
  have sameSymbolic : other = symbolic := Except.ok.inj (otherLowered.symm.trans
    (by simpa only [h.allocationIdentity, configuredProgram, atomicWide, literalWide, nozeroWide] using lowered))
  subst other
  have sameResolved : otherResolved = ⟨instructions, nodes, calls⟩ := Except.ok.inj (otherResolution.symm.trans (by
    simp only [resolveSymbolic, gathered, placed, pooled, instructionsRun, nodesRun, callsRun,
      bind, Except.bind, pure, Except.pure]))
  subst otherResolved
  have finalPools : image.poolOffsets = pools.offsets := by
    simpa only [imageEq, imagePools, samePools] using imagePools
  refine ⟨⟨symbolic, labels, all, bytes, gathered, ?_, ?_, ?_, ?_⟩, ?_⟩
  · simpa only [finalPools] using pooled
  · simpa only [intentions] using instructionsRun
  · simpa only [nodeFields] using nodesRun
  · simpa only [callFields] using callsRun
  · simpa only [h.allocationIdentity, configuredProgram, atomicWide, literalWide, nozeroWide] using lowered

#print axioms static_stream
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
