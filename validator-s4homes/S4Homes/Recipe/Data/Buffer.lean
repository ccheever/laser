import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Home
import S4Homes.Recipe.Data.Syntax

/-!
[observed] Syntax port of `S4Homes/R3/Data/Buffer.lean` to the atomic recipe builder.

[inferred] Runtime buffers retain their declared layout. Descriptor bases
and original pool bases are recovered from the full relation, including
forwarded constant parameters and canonical image-relative pool placement.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — use source buffer identities for scalar field addressing.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Showcase.FragmentV1.Hoare.CoreRules
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem context_descriptors {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (ctx : Context) (context : ContextAt atomicWide p image ir ctx) (data : DataRel p image a ir s) :
    DescriptorRel a ir.frame ctx.frame s := by
  obtain ⟨pc, related⟩ := data
  obtain ⟨layout, hl, function, _, descriptors⟩ := related.current
  have same := layout_unique p candidate image static layout ctx.frame hl context.2.2.2.2.2.1
    (function.trans context.2.2.2.2.2.2.1.symm)
  subst layout
  exact descriptors

theorem buffer_nonprivate {p : Program} {image : Image} {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (data : DataRel p image a ir s) (name : Name) (buffer : Buffer)
    (lookup : ir.frame.buffer name = .ok buffer) (nonprivate : name ≠ p.entry.frameArea) : buffer.role ≠ .frames := by
  obtain ⟨pc, related⟩ := data
  obtain ⟨_, _, _, _, _, _, _, privateName⟩ := related.frameShape.1
  intro role
  exact nonprivate ((buffer_name lookup).symm.trans (privateName buffer (buffer_member lookup) role))

theorem descriptor_base {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (ctx : Context) (context : ContextAt atomicWide p image ir ctx) (data : DataRel p image a ir s)
    (name : Name) (buffer : Buffer) (lookup : ir.frame.buffer name = .ok buffer)
    (nonprivate : name ≠ p.entry.frameArea) (home : DescriptorHome)
    (selected : descriptor ctx.frame name = .ok home) :
    home ∈ ctx.frame.descriptors ∧
      s.machine.mem.readLE (a.frames+BitVec.ofNat 64 (ctx.frame.offset+home.baseOffset)) 8 = buffer.base ∧
      SlotInitialized s (a.frames+BitVec.ofNat 64 (ctx.frame.offset+home.baseOffset)) := by
  have descriptors := context_descriptors static ctx context data
  have hm : home ∈ ctx.frame.descriptors ∧ home.name = name := by
    unfold descriptor requireSome at selected
    cases found : ctx.frame.descriptors.find? (·.name == name) with
    | none => simp [found] at selected
    | some actual =>
      have same : actual = home := by simpa [found] using selected
      subst actual
      exact ⟨List.mem_of_find?_eq_some found, by simpa only [beq_iff_eq] using List.find?_some found⟩
  have named : buffer.name ∈ ctx.frame.descriptors.map (·.name) :=
    List.mem_map.mpr ⟨home, hm.1, hm.2.trans (buffer_name lookup).symm⟩
  obtain ⟨actual, ha, actualName, base, _, initialized, _⟩ := descriptors buffer (buffer_member lookup)
    (buffer_nonprivate data name buffer lookup nonprivate) (Or.inr named)
  have same := name_injective (List.nodup_append.mp
    (context_buffer_names p candidate image static ir ctx context)).1 ha hm.1
    (actualName.trans ((buffer_name lookup).trans hm.2.symm))
  subst actual
  exact ⟨hm.1, by simpa only [BitVec.ofNat_add, BitVec.add_assoc] using base,
    by simpa only [SlotInitialized, BitVec.ofNat_add, BitVec.add_assoc] using initialized⟩

theorem pool_base {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (ctx : Context) (context : ContextAt atomicWide p image ir ctx) (data : DataRel p image a ir s)
    (name : Name) (buffer : Buffer) (lookup : ir.frame.buffer name = .ok buffer)
    (nonprivate : name ≠ p.entry.frameArea) (pool : Constant)
    (selected : p.constants.find? (·.name == name) = some pool) :
    buffer.layout = "u8" ∧ ∃ offset ∈ image.poolOffsets,
      offset.name = name ∧ buffer.base = a.imageBase+BitVec.ofNat 64 offset.offset := by
  have poolMember := List.mem_of_find?_eq_some selected
  have poolName : pool.name = name := by simpa only [beq_iff_eq] using List.find?_some selected
  have names := List.nodup_append.mp (context_buffer_names p candidate image static ir ctx context)
  have descriptors := context_descriptors static ctx context data
  have role : buffer.role = .constant := by
    by_cases role : buffer.role = .constant
    · exact role
    · obtain ⟨home, hm, homeName, _⟩ := descriptors buffer (buffer_member lookup)
        (buffer_nonprivate data name buffer lookup nonprivate) (Or.inl role)
      exact False.elim (names.2.2 home.name (List.mem_map.mpr ⟨home, hm, rfl⟩)
        pool.name (List.mem_map.mpr ⟨pool, poolMember, rfl⟩)
        (homeName.trans ((buffer_name lookup).trans poolName.symm)))
  obtain ⟨pc, related⟩ := data
  obtain ⟨region, regionMember, regionName, base, _, layout, _, identity⟩ :=
    related.constants ir.frame (by simp) buffer (buffer_member lookup) role
  have originalName := identity (List.mem_map.mpr ⟨pool, poolMember, poolName.trans (buffer_name lookup).symm⟩)
  obtain ⟨actual, actualMember, regionEq⟩ := List.mem_filterMap.mp regionMember
  cases placed : a.pools.find? (·.name == actual.name) with
  | none => simp [placed] at regionEq
  | some placement =>
    have same : (⟨actual.name, .constant, placement.base, actual.bytes.length, actual.alignment, false⟩ : Showcase.FragmentV1.Region) = region := by
      simpa only [placed, Option.map_some, Option.some.injEq] using regionEq
    have actualName : actual.name = name := (congrArg Showcase.FragmentV1.Region.name same).trans (originalName.symm.trans (buffer_name lookup))
    have placementMember := List.mem_of_find?_eq_some placed
    rw [related.artifactEntry.pools] at placementMember
    obtain ⟨offset, offsetMember, offsetEq⟩ := List.mem_map.mp placementMember
    have placementName : placement.name = actual.name := by simpa only [beq_iff_eq] using List.find?_some placed
    refine ⟨layout, offset, offsetMember, ?_, ?_⟩
    · exact (congrArg PoolPlacement.name offsetEq).trans (placementName.trans actualName)
    · exact base.trans ((congrArg Showcase.FragmentV1.Region.base same).symm.trans (congrArg PoolPlacement.base offsetEq).symm)

theorem static_buffer_cases (p : Program) (fn : Function) (frame : Frame)
    (static : staticFrame p fn = .ok frame) (buffer : Buffer) (member : buffer ∈ frame.buffers) :
    (∃ spec, Param.buffer spec ∈ fn.params ∧ buffer.name = spec.name ∧ buffer.layout = spec.layout) ∨
      (∃ pool ∈ p.constants, buffer.name = pool.name ∧ buffer.layout = "u8") := by
  let initial : State := {mem := fun _ => 0, initialized := fun _ => false}
  let buffers := fn.params.filterMap fun param => match param with
    | .buffer b => some (Buffer.mk b.name b.name .tokens 0 0 b.layout b.writable)
    | _ => none
  let pools := p.constants.map fun c => Buffer.mk c.name c.name .constant 0 c.bytes.length "u8" false
  change (do let pair ← allocateFrame fn initial; pure {pair.1 with buffers := buffers ++ pools}) = .ok frame at static
  cases allocated : allocateFrame fn initial with
  | error message => rw [allocated] at static; cases static
  | ok pair =>
    rw [allocated] at static
    have frameEq := Except.ok.inj static
    rw [← frameEq] at member
    rcases List.mem_append.mp member with parameter | constant
    · obtain ⟨param, hm, found⟩ := List.mem_filterMap.mp parameter
      cases param with
      | buffer spec => cases found; exact Or.inl ⟨spec, hm, rfl, rfl⟩
      | value | inout => cases found
    · obtain ⟨pool, hm, same⟩ := List.mem_map.mp constant
      subst buffer
      exact Or.inr ⟨pool, hm, rfl, rfl⟩

theorem buffer_layout {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (ctx : Context) (context : ContextAt atomicWide p image ir ctx) (data : DataRel p image a ir s)
    (name : Name) (runtime declared : Buffer) (lookup : ir.frame.buffer name = .ok runtime)
    (nonprivate : name ≠ p.entry.frameArea) (declaredLookup : ctx.types.buffer name = .ok declared) :
    runtime.layout = declared.layout := by
  rcases static_buffer_cases p ctx.fn ctx.types context.2.2.2.2.2.2.2.1 declared (buffer_member declaredLookup) with
    ⟨spec, param, specName, specLayout⟩ | ⟨pool, poolMember, poolName, poolLayout⟩
  · obtain ⟨pc, related⟩ := data
    obtain ⟨fn, fnLookup, _, _, _, uniqueBuffers, parameters, _⟩ := related.frameShape.1
    have fnEq : fn = ctx.fn := Except.ok.inj (fnLookup.symm.trans context.2.2.2.1)
    subst fn
    obtain ⟨actual, hm, actualName, actualLayout, _⟩ := parameters spec param
    have same := name_injective uniqueBuffers (buffer_member lookup) hm
      ((buffer_name lookup).trans ((buffer_name declaredLookup).symm.trans (specName.trans actualName.symm)))
    exact (congrArg Buffer.layout same).trans (actualLayout.trans specLayout.symm)
  · have selected : p.constants.find? (·.name == name) = some pool := by
      have named : pool.name = name := poolName.symm.trans (buffer_name declaredLookup)
      cases found : p.constants.find? (·.name == name) with
      | none =>
        have absent := List.find?_eq_none.mp found pool poolMember
        simp [named] at absent
      | some actual =>
        have actualName : actual.name = name := by simpa only [beq_iff_eq] using List.find?_some found
        have names := (List.nodup_append.mp (context_buffer_names p candidate image static ir ctx context)).2.1
        exact congrArg some (name_injective names (List.mem_of_find?_eq_some found) poolMember (actualName.trans named.symm))
    exact (pool_base static ctx context data name runtime lookup nonprivate pool selected).1.trans poolLayout.symm

end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
