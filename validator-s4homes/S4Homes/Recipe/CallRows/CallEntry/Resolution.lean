import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Static
import S4Homes.R3.ResolverTransport

/-!
[observed] The allocator resolver and final layout place pools after the same
code extent. Recover that equality from successful compilation, retaining
S3's generic resolver proofs through the existing item representation.
-- @ref LLP 0002.003#118-s4-the-route — resolve configured recipeCall windows using the actual image pools.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false

theorem itemBytes_append (xs ys : List Item) :
    itemBytes (xs ++ ys) = itemBytes xs + itemBytes ys := by
  simpa only [← itemBytes_transport, List.map_append] using
    Simulation.Frames.CallEntry.itemBytes_append (xs.map toS3Item) (ys.map toS3Item)

theorem gatherLabels_append (xs ys : List Item) (pc : Nat) (labels : Labels) :
    gatherLabels (xs ++ ys) pc labels = (do
      let (next, finish) ← gatherLabels xs pc labels
      gatherLabels ys finish next) := by
  simpa only [← gatherLabels_transport, List.map_append] using
    Certificate.gatherLabels_append (xs.map toS3Item) (ys.map toS3Item) pc labels

theorem resolveItems_append (code all : Labels) (xs ys : List Item) (pc : Nat) :
    resolveItems code all (xs ++ ys) pc = (do
      let a ← resolveItems code all xs pc
      let b ← resolveItems code all ys (pc + itemBytes xs)
      return a ++ b) := by
  simpa only [← resolveItems_transport, ← itemBytes_transport, List.map_append] using
    Certificate.resolveItems_append code all (xs.map toS3Item) (ys.map toS3Item) pc

theorem gatherLabels_bytes (items : List Item) (pc : Nat) (labels output : Labels) (endByte : Nat)
    (h : gatherLabels items pc labels = .ok (output, endByte)) :
    endByte = pc + itemBytes items := by
  simpa only [← itemBytes_transport] using Simulation.Frames.gatherLabels_bytes
    (items.map toS3Item) pc labels output endByte (by simpa only [gatherLabels_transport] using h)

theorem gatherLabels_wf (items : List Item) (pc : Nat) (labels output : Labels) (endByte : Nat)
    (wf : labels.WF) (h : gatherLabels items pc labels = .ok (output, endByte)) : output.WF :=
  Simulation.Frames.gatherLabels_wf (items.map toS3Item) pc labels output endByte wf
    (by simpa only [gatherLabels_transport] using h)

theorem gatherLabels_preserves (items : List Item) (pc : Nat) (labels output : Labels)
    (endByte : Nat) (wf : labels.WF)
    (h : gatherLabels items pc labels = .ok (output, endByte)) (name : Label) (offset : Nat)
    (found : labels[name]? = some offset) : output[name]? = some offset :=
  Simulation.Frames.gatherLabels_preserves (items.map toS3Item) pc labels output endByte wf
    (by simpa only [gatherLabels_transport] using h) name offset found

theorem resolveItems_length (items : List Item) (pc : Nat) (labels all : Labels)
    (instructions : List Arm64.Instr) (h : resolveItems labels all items pc = .ok instructions) :
    4 * instructions.length = itemBytes items := by
  simpa only [← itemBytes_transport] using Simulation.Frames.resolveItems_length
    (items.map toS3Item) pc labels all instructions (by simpa only [resolveItems_transport] using h)

private theorem checkedImage_eq {p : Program} {raw image : Image}
    (h : Encode.checkedImage p raw = .ok image) : image = raw := by
  unfold Encode.checkedImage at h
  split at h <;> simp_all

private theorem firstPass_bytes (instructions : List Arm64.Instr) (pc : Nat)
    (labels output : Encode.LabelMap) (bytes : Nat)
    (h : Encode.firstPass (instructions.map Item.instruction) pc labels = .ok (output, bytes)) :
    bytes = pc + 4 * instructions.length := by
  induction instructions generalizing pc with
  | nil => cases h; simp
  | cons instruction rest ih =>
    simp only [List.map_cons, Encode.firstPass] at h
    split at h
    · have := ih (pc+4) h
      simp only [List.length_cons]
      omega
    · cases h

private theorem layoutResolved_pools {p : Program} {candidate : AllocationCandidate}
    {resolved : Resolved} {image : Image}
    (h : layoutResolved p candidate resolved = .ok image) :
    ∃ pools, Encode.placePools p.constants (4 * resolved.instructions.length) = .ok pools ∧
      image.poolOffsets = pools.offsets := by
  unfold layoutResolved Encode.layoutRaw at h
  obtain ⟨⟨codeLabels, codeBytes⟩, first, h⟩ := (bind_ok _ _ _).mp h
  have size := firstPass_bytes resolved.instructions 0 [(functionLabel p.entry.function, 0)]
    codeLabels codeBytes first
  simp only [Nat.zero_add] at size
  obtain ⟨pools, placed, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨allLabels, _, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨entry, _, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨pair, _, h⟩ := (bind_ok _ _ _).mp h
  cases h
  exact ⟨pools, size ▸ placed, rfl⟩

theorem static_resolution (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) :
    ∃ symbolic labels bytes all,
      recipeProgram atomicWide p image.allocation = .ok symbolic ∧
      gatherLabels symbolic.items 0 {} = .ok (labels, bytes) ∧
      withPools labels image.poolOffsets = .ok all ∧
      resolveItems labels all symbolic.items 0 = .ok image.intentions ∧
      symbolic.nodes.mapM (resolveNode labels) = .ok image.nodes ∧
      symbolic.calls.mapM (resolveCall labels) = .ok image.calls := by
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
  obtain ⟨resolved, resolution, laidOut⟩ := (bind_ok _ _ _).mp laidOut
  obtain ⟨imagePools, imagePoolRun, imagePoolEq⟩ := layoutResolved_pools laidOut
  obtain ⟨sameSymbolic, sameResolved, sameLowered, sameResolution, instructions, nodes, calls⟩ := compiled_symbolic h
  have sameSymbolicEq : sameSymbolic = symbolic := Except.ok.inj
    (sameLowered.symm.trans (by simpa only [h.allocationIdentity, configuredProgram, atomicWide, literalWide, nozeroWide] using lowered))
  subst sameSymbolic
  have sameResolvedEq : sameResolved = resolved := Except.ok.inj (sameResolution.symm.trans resolution)
  subst sameResolved
  unfold resolveSymbolic at resolution
  obtain ⟨⟨labels, bytes⟩, gathered, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨pools, poolRun, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨all, allRun, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨is, resolvedInstructions, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨ns, resolvedNodes, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨cs, resolvedCalls, resolution⟩ := (bind_ok _ _ _).mp resolution
  cases resolution
  have bytesEq : bytes = 4 * is.length := by
    have := gatherLabels_bytes symbolic.items 0 {} labels bytes gathered
    have := resolveItems_length symbolic.items 0 labels all is resolvedInstructions
    omega
  rw [bytesEq] at poolRun
  have samePools : pools = imagePools := Except.ok.inj (poolRun.symm.trans imagePoolRun)
  have poolEq : image.poolOffsets = pools.offsets := by
    simpa only [imageEq, samePools] using imagePoolEq
  exact ⟨symbolic, labels, bytes, all,
    by simpa only [h.allocationIdentity, configuredProgram, atomicWide, literalWide, nozeroWide] using lowered, gathered, poolEq.symm ▸ allRun,
    by simpa only [instructions] using resolvedInstructions,
    by simpa only [nodes] using resolvedNodes, by simpa only [calls] using resolvedCalls⟩

#print axioms static_resolution
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
