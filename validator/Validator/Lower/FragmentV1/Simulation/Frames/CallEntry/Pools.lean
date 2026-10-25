import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.SetupFrame
import Validator.Lower.FragmentV1.Simulation.Expressions.LengthInputs

/-!
[inferred] Original constant names refer to their canonical image pool, while
forwarded constant aliases use explicit parameter descriptors. Resolution and
the raw entry's pool placement must name the same image-relative offset.
-- @ref LLP 0002.003#34-producers — locate immutable descriptor arguments at their actual pool addresses.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate
open Showcase.FragmentV1.Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false

def addPools (labels : Labels) : List FragmentV1Machine.PoolOffset → LowerM Labels
  | [] => .ok labels
  | pool :: rest =>
    if labels.contains pool.name then .error (.layout ("duplicate pool label: " ++ pool.name))
    else addPools (labels.insert pool.name pool.offset) rest

theorem withPools_eq (labels : Labels) (pools : List FragmentV1Machine.PoolOffset) :
    withPools labels pools = addPools labels pools := by
  induction pools generalizing labels with
  | nil => rfl
  | cons pool rest ih =>
    unfold withPools at ih ⊢
    simp only [List.forIn_cons, addPools]
    split
    · rfl
    · simpa only [bind, Except.bind, pure, Except.pure] using ih (labels.insert pool.name pool.offset)

theorem addPools_preserves (initial : Labels) (pools : List FragmentV1Machine.PoolOffset)
    (output : Labels) (wf : initial.WF) (run : addPools initial pools = .ok output) :
    output.WF ∧ Expressions.Submap initial output := by
  induction pools generalizing initial with
  | nil => cases run; exact ⟨wf, Expressions.Submap.refl _⟩
  | cons pool rest ih =>
    simp only [addPools] at run
    split at run
    · cases run
    · rename_i missing
      obtain ⟨outWF, submap⟩ := ih _ wf.insert run
      refine ⟨outWF, ?_⟩
      intro name value found
      apply submap name value
      rw [Std.TreeMap.Raw.getElem?_insert wf]
      split
      · rename_i equal
        have same : pool.name = name := Std.compare_eq_eq_iff_eq.mp equal
        subst name
        have present : initial.contains pool.name = true := by
          rw [Std.TreeMap.Raw.contains_eq_isSome_getElem? wf, found]
          rfl
        exact False.elim (missing present)
      · exact found

theorem pool_label (initial : Labels) (pools : List FragmentV1Machine.PoolOffset)
    (output : Labels) (wf : initial.WF) (run : withPools initial pools = .ok output)
    (pool : FragmentV1Machine.PoolOffset) (member : pool ∈ pools) :
    output[pool.name]? = some pool.offset := by
  rw [withPools_eq] at run
  induction pools generalizing initial with
  | nil => cases member
  | cons first rest ih =>
    simp only [addPools] at run
    split at run
    · cases run
    · rcases List.mem_cons.mp member with rfl | tail
      · apply (addPools_preserves (initial.insert pool.name pool.offset) rest output wf.insert run).2
        exact Std.TreeMap.Raw.getElem?_insert_self wf
      · exact ih _ wf.insert run tail

theorem context_descriptors (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (context : ContextAt p image ir ctx) (data : DataRel p image a ir s) :
    DescriptorRel a ir.frame ctx.frame s := by
  obtain ⟨_, related⟩ := data
  obtain ⟨layout, member, function, _, descriptor⟩ := related.current
  have same := layout_unique p candidate image static layout ctx.frame member context.2.2.2.2.1
    (function.trans context.2.2.2.2.2.1.symm)
  simpa only [same, DescriptorRel, SlotInitialized, withPC] using descriptor

theorem buffer_not_frames (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (name : Name) (buffer : Buffer) (found : ir.frame.buffer name = .ok buffer)
    (notFrameArea : name ≠ p.entry.frameArea) : buffer.role ≠ .frames := by
  obtain ⟨_, related⟩ := data
  obtain ⟨_, _, _, _, _, _, _, privateName⟩ := related.frameShape.1
  intro frames
  exact notFrameArea ((buffer_name found).symm.trans (privateName buffer (buffer_member found) frames))

theorem pool_input (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (context : ContextAt p image ir ctx) (data : DataRel p image a ir s)
    (name : Name) (buffer : Buffer) (pool : Constant)
    (bufferFound : ir.frame.buffer name = .ok buffer) (notFrameArea : name ≠ p.entry.frameArea)
    (poolFound : p.constants.find? (·.name == name) = some pool) :
    ∃ offset ∈ image.poolOffsets, offset.name = pool.name ∧
      buffer.base = a.imageBase + BitVec.ofNat 64 offset.offset ∧ buffer.length = pool.bytes.length := by
  have poolMember := List.mem_of_find?_eq_some poolFound
  have poolName : pool.name = name := by simpa using List.find?_some poolFound
  have names := List.nodup_append.mp (Expressions.context_buffer_names p candidate image static ir ctx context)
  have descriptors := context_descriptors p candidate image static a ir s ctx context data
  have notPrivate := buffer_not_frames p image a ir s data name buffer bufferFound notFrameArea
  have constant : buffer.role = .constant := by
    by_cases constant : buffer.role = .constant
    · exact constant
    · obtain ⟨home, hm, homeName, _⟩ := descriptors buffer (buffer_member bufferFound)
        notPrivate (Or.inl constant)
      exact False.elim (names.2.2 home.name (List.mem_map.mpr ⟨home, hm, rfl⟩)
        pool.name (List.mem_map.mpr ⟨pool, poolMember, rfl⟩)
        (homeName.trans ((buffer_name bufferFound).trans poolName.symm)))
  obtain ⟨_, related⟩ := data
  obtain ⟨region, regionMember, regionName, base, length, _, _, identity⟩ :=
    related.constants ir.frame (by simp) buffer (buffer_member bufferFound) constant
  have named : buffer.name = region.name := identity
    (List.mem_map.mpr ⟨pool, poolMember, poolName.trans (buffer_name bufferFound).symm⟩)
  obtain ⟨actual, actualMember, foundRegion⟩ := List.mem_filterMap.mp regionMember
  cases placementFound : a.pools.find? (·.name == actual.name) with
  | none => simp [poolRegions, placementFound] at foundRegion
  | some placement =>
    have regionEq : (⟨actual.name, .constant, placement.base, actual.bytes.length,
        actual.alignment, false⟩ : Showcase.FragmentV1.Region) = region := by
      simpa only [placementFound, Option.map_some, Option.some.injEq] using foundRegion
    have actualEq : actual = pool := key_injective (·.name) p.constants names.2.1 actual pool
      actualMember poolMember ((congrArg Showcase.FragmentV1.Region.name regionEq).trans
        (named.symm.trans ((buffer_name bufferFound).trans poolName.symm)))
    subst actual
    have placementMember := List.mem_of_find?_eq_some placementFound
    rw [related.artifactEntry.pools] at placementMember
    obtain ⟨offset, offsetMember, offsetEq⟩ := List.mem_map.mp placementMember
    have placementName : placement.name = pool.name := by simpa using List.find?_some placementFound
    refine ⟨offset, offsetMember, (congrArg PoolPlacement.name offsetEq).trans placementName, ?_, ?_⟩
    · rw [← regionEq] at base
      exact base.trans (congrArg PoolPlacement.base offsetEq).symm
    · simpa only [← regionEq] using length

#print axioms pool_label
#print axioms pool_input
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
