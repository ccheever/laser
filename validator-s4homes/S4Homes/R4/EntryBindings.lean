import S4Homes.R4.EntryRegisters
import Validator.Lower.FragmentV1.Simulation.Boundary.EntryBindings

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/EntryBindings.lean`; S3 source stays unchanged.
[inferred] Only the two explicit scalar inputs define fresh source cells.
All other locals remain undefined. Checked home metadata, captured slots and
assigned-register reloads establish BindingRel without a source-state oracle.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive source bindings from successful raw entry.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Simulation.Boundary
set_option Elab.async false

theorem entry_home_metadata (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image) :
    (entry.ctx.frame.homes.map (·.name)).Nodup ∧
    (∀ home ∈ entry.ctx.frame.homes, home.indirect = false) ∧
    (∀ decl ∈ entry.ctx.fn.locals, ∃ home ∈ entry.ctx.frame.homes,
      home.name = decl.name ∧ home.ty = decl.ty) := by
  have metaInfo := (h.allocation.2.2.1 entry.ctx.frame entry.frameMember).2.2.2.2.2.2.2.1
    entry.ctx.fn (function_member _ _ _ entry.root) entry.frameName.symm
  have names := staticFrame_names p entry.ctx.fn entry.ctx.types entry.types
  have homes : (entry.ctx.frame.homes.map (·.name)).Nodup := by rw [metaInfo.1]; exact names
  refine ⟨homes,?_,?_⟩
  · intro home hm
    have hmode := (metaInfo.2.2.1 home hm).1
    rw [hmode]
    unfold inoutFormal
    rw [entry.parameters]
    rfl
  · intro decl hd
    have hm : decl.name ∈ entry.ctx.frame.homes.map (·.name) := by
      rw [metaInfo.1]
      exact List.mem_map.mpr ⟨decl,hd,rfl⟩
    obtain ⟨home,hh,hname⟩ := List.mem_map.mp hm
    obtain ⟨original,ho,hn,ht⟩ := (metaInfo.2.2.1 home hh).2.1
    have same : original = decl := Hoare.member_eq_of_key names ho hd (hn.symm.trans hname)
    exact ⟨home,hh,hname,ht.trans (congrArg Local.ty same)⟩

attribute [local irreducible] preparationCode Word.execute SlotInitialized

theorem preparation_bindingRel (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir) :
    BindingRel image a ir (Word.execute (preparationCode entry.homes) (lift p a raw)) ir.frame entry.ctx.frame true := by
  obtain ⟨names,modes,homes⟩ := entry_home_metadata p candidate image h entry
  obtain ⟨fn,hfn,_,hdecls,_⟩ := entryStart_shape p a raw.mem ir hir
  have sameFn : fn = entry.ctx.fn := Except.ok.inj (hfn.symm.trans entry.root)
  subst fn
  have hn := home_member _ _ _ entry.homes.logicalLengthLookup
  have hc := home_member _ _ _ entry.homes.tokenCapacityLookup
  have nname := lookup_home_name _ _ _ entry.homes.logicalLengthLookup
  have cname := lookup_home_name _ _ _ entry.homes.tokenCapacityLookup
  have slots := preparation_parameter_values p candidate image h entry a raw ir he ha hir
  have regs := preparation_register_values p candidate image h entry a raw ir he ha hir
  intro binding hb
  have declMember : binding.decl ∈ entry.ctx.fn.locals := by
    rw [← hdecls]
    exact List.mem_map.mpr ⟨binding,hb,rfl⟩
  obtain ⟨home,hm,hname,htype⟩ := homes binding.decl declMember
  have mode := modes home hm
  refine ⟨home,hm,hname,htype,?_,?_⟩
  · simp only [mode,Bool.false_eq_true,false_implies]
  · intro value hv
    obtain ⟨origin,htyped⟩ := entryStart_value_origin p a raw.mem ir hir binding hb value hv
    refine ⟨htyped,?_⟩
    rcases origin with ⟨hnm,rfl⟩ | ⟨hcm,rfl⟩
    · have same : home = entry.homes.logicalLength :=
        Hoare.member_eq_of_key names hm hn (hname.trans (hnm.trans (by simpa only [entry.program] using nname.symm)))
      subst home
      have modeN := modes entry.homes.logicalLength hn
      cases hr : entry.homes.logicalLength.register with
      | none =>
        simp only [modeN,hr,Option.isSome_none,Bool.true_and,Bool.false_and,Bool.not_false,ite_false]
        refine ⟨slots.1.1,?_,?_⟩
        · simp only [← htype,entry.lengthType,Ty.read,Width.bits,BitVec.setWidth_eq,Bool.false_eq_true,ite_false,slots.1.2]
        · exact slots.1.2
      | some r =>
        simpa only [modeN,hr,Option.isSome_some,Bool.true_and,Bool.not_false,ite_true,
          Option.getD_some,valueBits,Width.bits,BitVec.setWidth_eq] using regs.1 r hr
    · have same : home = entry.homes.tokenCapacity :=
        Hoare.member_eq_of_key names hm hc (hname.trans (hcm.trans (by simpa only [entry.program] using cname.symm)))
      subst home
      have modeC := modes entry.homes.tokenCapacity hc
      cases hr : entry.homes.tokenCapacity.register with
      | none =>
        simp only [modeC,hr,Option.isSome_none,Bool.true_and,Bool.false_and,Bool.not_false,ite_false]
        refine ⟨slots.2.1,?_,?_⟩
        · simp only [← htype,entry.capacityType,Ty.read,Width.bits,BitVec.setWidth_eq,Bool.false_eq_true,ite_false,slots.2.2]
        · exact slots.2.2
      | some r =>
        simpa only [modeC,hr,Option.isSome_some,Bool.true_and,Bool.not_false,ite_true,
          Option.getD_some,valueBits,Width.bits,BitVec.setWidth_eq] using regs.2 r hr

#print axioms preparation_bindingRel
end Validator.Lower.FragmentV1.S4Homes.R4
