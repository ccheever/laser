import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.StoreRegister
import S4Homes.R3.ReadOnly

/-!
[observed] Address forwarding loads only indirect pointer slots. BindingRel's
alias field initializes those slots even when the borrowed cell is undefined.
-- @ref LLP 0002.003#118-s4-the-route — forward initialized pointers without reading undefined scalar homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Simulation.Frames
set_option backward.isDefEq.respectTransparency false

theorem indirect_home_initialized (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (function : layout.function = ir.frame.function) (home : Home) (hm : home ∈ layout.homes)
    (indirect : home.indirect = true) : SlotInitialized s (homeAddress a layout home) := by
  obtain ⟨fn, lookup, declarations, _⟩ := related.frameShape.1
  have fnFacts := lookup_function lookup
  have checked := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnFacts.1
    (fnFacts.2.trans function.symm)
  obtain ⟨decl, declMember, declName, _⟩ := (checked.2.2.1 home hm).2.1
  have dm : decl ∈ ir.frame.bindings.map (·.decl) := declarations.symm ▸ declMember
  obtain ⟨binding, bm, bindingDecl⟩ := List.mem_map.mp dm
  obtain ⟨flag, bindings⟩ := active_bindingRel p candidate image static a ir s related ir.frame (by simp)
    layout member function
  obtain ⟨other, om, name, _, aliases, _⟩ := bindings binding bm
  have homeEq := home_name_unique p candidate image static ir ir.frame related.frameShape.1 layout member function
    other home om hm (name.trans ((congrArg Local.name bindingDecl).trans declName.symm))
  subst other
  exact (aliases indirect).1

theorem homePointer_recipe (layout : FunctionFrame) (home : Home) :
    R3.ActionCode (FragmentV1Alloc.homePointer layout home 0) (compactHomePointer layout home) := by
  unfold FragmentV1Alloc.homePointer compactHomePointer
  split
  · exact R3.action_memoryAt true .x 0 6 _
  · exact R3.action_sequence _ _ _ _ (R3.action_constant 0 _)
      (R3.action_instruction (add 0 6 0))
theorem forwardAddress_recipe (source : FunctionFrame) (home : Home) (callee : FunctionFrame) (offset : Nat) :
    R3.ActionCode (do FragmentV1Alloc.homePointer source home 0; FragmentV1Alloc.slot false 0 callee offset)
      (forwardAddress source home callee offset) :=
  R3.action_sequence _ _ _ _ (homePointer_recipe source home) (R3.action_memoryAt false .x 0 6 _)
theorem encoded_homePointer (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (function : layout.function = ir.frame.function)
    (home : Home) (hm : home ∈ layout.homes)
    (located : Word.Located image (compactHomePointer layout home) s) :
    ∃ t, t = Word.execute (compactHomePointer layout home) s ∧ Word.Segment image s t ∧
      DataRel p image a ir t ∧ t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized ∧
      t.machine.x 0 = (if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8
        else homeAddress a layout home) := by
  obtain ⟨pc, related⟩ := data
  have base : s.machine.x 6 = a.frames := related.frameBase
  let code := compactHomePointer layout home
  have memory : (Word.execute code s).machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact homePointer_mem layout home s.machine
  have initialized := execute_no_stores code s (homePointer_no_stores layout home)
  have reserved := Word.reserved_execute code s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s located i hi))
  refine ⟨Word.execute code s, rfl, ⟨_, rfl, located, ?_⟩, ?_, memory, initialized, ?_⟩
  · unfold code compactHomePointer
    cases indirect : home.indirect with
    | false => simpa only [indirect, Bool.false_eq_true, ite_false] using compactAddress_safe 0 6 (layout.offset+home.offset) s
    | true =>
      simp only [indirect, ite_true]
      apply compactSlot_safe p a s 0 _ true base ?_ related.artifactEntry.frameNoWrap
        (allocation_slot_bound p image.allocation static.allocation layout member home.offset (home_is_slot layout home hm))
        (fun _ => indirect_home_initialized p candidate image static a ir (withPC s pc) related layout member function home hm indirect)
      rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
      exact privateFrameRegion_mem p a
  · apply dataRel_readOnly p image a ir (withPC s pc) _ related memory initialized (Word.execute_entry code s)
      ?_ reserved.2.1 reserved.1 reserved.2.2
    intro frame hf h hh r hr
    have bounds := (allocated_register_bounds p image.allocation static.allocation frame hf h hh r hr).1
    have nonzero : r ≠ (0 : Fin 31) := by
      intro equal
      have val := congrArg Fin.val equal
      change r.val = 0 at val
      omega
    have scratch : r ≠ (17 : Fin 31) := by
      intro equal
      have val := congrArg Fin.val equal
      change r.val = 17 at val
      omega
    rw [Word.execute_machine]
    exact homePointer_other layout home s.machine r nonzero scratch
  · rw [Word.execute_machine]
    simpa only [base, homeAddress] using compactHomePointer_value s.machine layout home

#print axioms encoded_homePointer
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
