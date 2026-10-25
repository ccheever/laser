import S4Homes.R4.CompilerFacts
import Validator.Lower.FragmentV1Alloc.EncodingProof

/-!
[inferred] Successful compilation exposes actual builder and resolver runs.
The final layout's instruction and metadata projections are preserved through
the two checked-image wrappers, rather than assumed as a new certificate.
-- @ref LLP 0002.003#118-s4-the-route — recover configured compilation syntax.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false

theorem bind_ok {ε α β : Type} (action : Except ε α) (next : α → Except ε β)
    (value : β) (h : (action >>= next) = .ok value) :
    ∃ result, action = .ok result ∧ next result = .ok value := by
  cases ha : action with
  | error e => simp [ha, bind, Except.bind] at h
  | ok result => exact ⟨result, rfl, by simpa only [ha, bind, Except.bind] using h⟩

theorem firstPass_literal (instructions : List Arm64.Instr) (pc : Nat)
    (labels output : Encode.LabelMap) (finish : Nat)
    (h : Encode.firstPass (instructions.map Item.instruction) pc labels = .ok (output,finish)) :
    output = labels ∧ finish = pc+4*instructions.length := by
  induction instructions generalizing pc with
  | nil =>
    obtain ⟨rfl,rfl⟩ := Prod.mk.inj (Except.ok.inj h)
    exact ⟨rfl, by simp⟩
  | cons instruction rest ih =>
    simp only [List.map_cons, Encode.firstPass] at h
    split at h
    · obtain ⟨hl, hf⟩ := ih (pc+4) h
      exact ⟨hl, by simp only [List.length_cons]; omega⟩
    · contradiction

theorem layoutResolved_fields (p : Program) (candidate : AllocationCandidate)
    (resolved : FragmentV1Alloc.Resolved) (image : Image)
    (h : layoutResolved p candidate resolved = .ok image) :
    image.entryOffset = 0 ∧ image.intentions = resolved.instructions ∧
      image.nodes = resolved.nodes ∧ image.calls = resolved.calls ∧
      ∃ pools, Encode.placePools p.constants (4*resolved.instructions.length) = .ok pools ∧
        image.poolOffsets = pools.offsets := by
  unfold layoutResolved Encode.layoutRaw at h
  obtain ⟨⟨labels,bytes⟩, first, h⟩ := bind_ok _ _ _ h
  rw [firstPass_entry] at first
  obtain ⟨rfl, rfl⟩ := firstPass_literal resolved.instructions 0
    [(functionLabel p.entry.function,0)] labels bytes first
  simp only [Nat.zero_add] at h
  obtain ⟨pools, hp, h⟩ := bind_ok _ _ _ h
  obtain ⟨all, _install, h⟩ := bind_ok _ _ _ h
  obtain ⟨entry, he, h⟩ := bind_ok _ _ _ h
  obtain ⟨⟨instructions,words⟩, hi, h⟩ := bind_ok _ _ _ h
  have entryZero : entry = 0 := by
    change (match ([(functionLabel p.entry.function, (0 : Nat))] : Encode.LabelMap).lookup
        (functionLabel p.entry.function) with
      | some offset => Except.ok offset
      | none => Except.error (CompileError.layout _)) = .ok entry at he
    simp only [List.lookup, beq_self_eq_true, ite_true] at he
    exact (Except.ok.inj he).symm
  rw [secondPass_entry, secondPass_instructions] at hi
  obtain ⟨code, _encoded, hi⟩ := bind_ok _ _ _ hi
  obtain ⟨rfl,rfl⟩ := Prod.mk.inj (Except.ok.inj hi)
  have imageEq := Except.ok.inj h
  subst image
  exact ⟨entryZero, rfl, rfl, rfl, pools, hp, rfl⟩

theorem compiled_parts (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image) :
    ∃ symbolic resolved,
      lowerProgram nozeroWide p candidate = .ok symbolic ∧
      resolveSymbolic p symbolic = .ok resolved ∧
      image.entryOffset = 0 ∧ image.intentions = resolved.instructions ∧
      image.nodes = resolved.nodes ∧ image.calls = resolved.calls ∧
      ∃ pools, Encode.placePools p.constants (4*resolved.instructions.length) = .ok pools ∧
        image.poolOffsets = pools.offsets := by
  obtain ⟨raw, emitted, rfl⟩ := compiled_raw p candidate image compiled
  obtain ⟨shape, noLanes⟩ := compiled_shape p candidate _ compiled
  unfold emitImageRaw at emitted
  simp only [decide_eq_true shape, Bool.not_true, Bool.false_eq_true, ite_false, noLanes] at emitted
  cases prep : p.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) <;>
    simp only [prep, Bool.not_true, Bool.not_false, Bool.false_eq_true, ite_true, ite_false] at emitted
  · cases emitted
  obtain ⟨symbolic, lowered, emitted⟩ := bind_ok _ _ _ emitted
  unfold layoutSymbolic at emitted
  obtain ⟨resolved, resolution, layout⟩ := bind_ok _ _ _ emitted
  obtain ⟨entry, instructions, nodes, calls, pools, hp, offsets⟩ :=
    layoutResolved_fields p candidate resolved raw layout
  exact ⟨symbolic, resolved, lowered, resolution, entry, instructions, nodes, calls,
    pools, hp, offsets⟩

#print axioms layoutResolved_fields
#print axioms compiled_parts
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
