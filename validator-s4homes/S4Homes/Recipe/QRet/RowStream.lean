import S4Homes.Recipe.QRet.RowWindow
import Validator.Lower.FragmentV1Alloc.EncodingProof

/-!
[observed] Expose the configured raw layout to identify its pool table with
the same table used by symbolic resolution. No legacy certificate is assumed.
-- @ref LLP 0002.003#118-s4-the-route — retain exact configured pool offsets and node locations.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false

theorem checkedImage_eq {p : Program} {raw image : Image}
    (h : Encode.checkedImage p raw = .ok image) : image = raw := by
  unfold Encode.checkedImage at h
  split at h <;> simp_all

theorem layoutResolved_fields {p : Program} {candidate : AllocationCandidate}
    {resolved : FragmentV1Alloc.Resolved} {image : Image}
    (h : FragmentV1Alloc.layoutResolved p candidate resolved = .ok image) :
    image.intentions = resolved.instructions ∧ image.nodes = resolved.nodes ∧ image.calls = resolved.calls ∧ image.allocation = candidate := by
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
  exact ⟨same, rfl, rfl, rfl⟩

theorem compiled_raw {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) :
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
  have fields := layoutResolved_fields laidOut
  have rawEq : raw = image := by
    rw [imageEq]
    cases raw
    simp_all
  refine ⟨symbolic, resolved, ?_, resolution, ?_⟩
  · simpa only [h.allocationIdentity, configuredProgram, atomicWide, literalWide, nozeroWide] using lowered
  · simpa only [h.allocationIdentity, rawEq] using laidOut

theorem firstPass_bytes (instructions : List Arm64.Instr) (pc : Nat)
    (labels output : Encode.LabelMap) (bytes : Nat)
    (run : Encode.firstPass (instructions.map Item.instruction) pc labels = .ok (output,bytes)) :
    bytes = pc + 4*instructions.length := by
  induction instructions generalizing pc labels with
  | nil => cases run; simp
  | cons instruction instructions ih =>
    simp only [List.map_cons, Encode.firstPass] at run
    split at run
    · have rest := ih (pc+4) labels run
      simp only [List.length_cons]
      omega
    · cases run

theorem layoutResolved_pools {p : Program} {candidate : AllocationCandidate}
    {resolved : FragmentV1Alloc.Resolved} {image : Image}
    (run : FragmentV1Alloc.layoutResolved p candidate resolved = .ok image) :
    ∃ pools, Encode.placePools p.constants (4*resolved.instructions.length) = .ok pools ∧
      image.poolOffsets = pools.offsets := by
  unfold FragmentV1Alloc.layoutResolved Encode.layoutRaw at run
  obtain ⟨⟨labels, bytes⟩, first, run⟩ := (bind_ok _ _ _).mp run
  have count := firstPass_bytes resolved.instructions 0 [(functionLabel p.entry.function,0)] labels bytes first
  simp only [Nat.zero_add] at count
  obtain ⟨pools, placed, run⟩ := (bind_ok _ _ _).mp run
  obtain ⟨all, _, run⟩ := (bind_ok _ _ _).mp run
  obtain ⟨entry, _, run⟩ := (bind_ok _ _ _).mp run
  obtain ⟨⟨code, words⟩, _, run⟩ := (bind_ok _ _ _).mp run
  cases run
  exact ⟨pools, by simpa only [count] using placed, rfl⟩

structure Stream (image : Image) where
  symbolic : BuildState
  labels : Labels
  allLabels : Labels
  endByte : Nat
  gathered : gatherLabels symbolic.items 0 {} = .ok (labels,endByte)
  pools : withPools labels image.poolOffsets = .ok allLabels
  instructions : resolveItems labels allLabels symbolic.items 0 = .ok image.intentions
  nodes : symbolic.nodes.mapM (resolveNode labels) = .ok image.nodes
  calls : symbolic.calls.mapM (resolveCall labels) = .ok image.calls

theorem static_stream {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : QRet.Static p candidate image) :
    ∃ stream : Stream image, S4Homes.recipeProgram atomicWide p image.allocation = .ok stream.symbolic := by
  obtain ⟨symbolic, resolved, lowered, resolution, laidOut⟩ := compiled_raw h
  obtain ⟨intentions, nodes, calls, _⟩ := layoutResolved_fields laidOut
  obtain ⟨pools, placed, poolOffsets⟩ := layoutResolved_pools laidOut
  unfold FragmentV1Alloc.resolveSymbolic at resolution
  obtain ⟨⟨labels,bytes⟩, gathered, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨actualPools, actualPlaced, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨all, allPools, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨instructions, instructionsRun, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨ns, nodesRun, resolution⟩ := (bind_ok _ _ _).mp resolution
  obtain ⟨cs, callsRun, resolution⟩ := (bind_ok _ _ _).mp resolution
  cases resolution
  have byteCount : bytes = 4*instructions.length := by
    have counted := gathered_size _ _ _ _ _ gathered
    have sized := resolveItems_length _ _ _ _ _ instructionsRun
    omega
  have poolEq : actualPools = pools := by
    rw [byteCount, placed] at actualPlaced
    exact Except.ok.inj actualPlaced.symm
  subst actualPools
  refine ⟨⟨symbolic, labels, all, bytes, gathered, ?_, ?_, ?_, ?_⟩, lowered⟩
  · simpa only [poolOffsets] using allPools
  · simpa only [intentions] using instructionsRun
  · simpa only [nodes] using nodesRun
  · simpa only [calls] using callsRun

#print axioms static_stream

end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
