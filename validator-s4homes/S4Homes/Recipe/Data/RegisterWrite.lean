import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.HomeWrite

/-!
[observed] Syntax port of `S4Homes/R3/Data/RegisterWrite.lean` to the atomic recipe builder.

[inferred] A direct current-frame cell has no suspended borrower. Register
assignment therefore changes one current binding and leaves every caller's
memory representation intact.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve the full data relation for allocated-register assignments.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem current_frame_ne_caller (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (caller : Caller) (member : caller ∈ ir.callers) : ir.frame ≠ caller.frame := by
  intro equal
  exact (List.pairwise_cons.mp related.activeDistinct).1 caller.frame.function
    (List.mem_map.mpr ⟨caller, member, rfl⟩) (congrArg Frame.function equal)

theorem direct_current_not_borrowed (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
    (function : layout.function = ir.frame.function) (binding : Binding) (hb : binding ∈ ir.frame.bindings)
    (home : Home) (hm : home ∈ layout.homes) (name : home.name = binding.decl.name)
    (direct : home.indirect = false) (caller : Caller) (hc : caller ∈ ir.callers)
    (other : Binding) (ho : other ∈ caller.frame.bindings) : other.cell ≠ binding.cell := by
  obtain ⟨otherLayout, hol, hof, bindings, _⟩ := related.callers caller hc
  obtain ⟨otherHome, hom, hon, _, aliases, _⟩ := bindings other ho
  intro same
  cases indirect : otherHome.indirect with
  | false =>
    have owners := direct_owner_unique p candidate image static a ir s related
      ir.frame caller.frame (by simp) (List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, hc, rfl⟩))
      layout otherLayout hl hol function hof binding other hb ho home otherHome hm hom name hon direct indirect same.symm
    exact current_frame_ne_caller p image a ir s related caller hc owners.1
  | true =>
    obtain ⟨_, ancestorCaller, older, ancestor, ha, af, ah, hah, ad, _, _, _, ab, hab, an, ac⟩ := aliases indirect
    have member := olderCallers_mem ir caller.frame ancestorCaller older
    have owners := direct_owner_unique p candidate image static a ir s related
      ir.frame ancestorCaller.frame (by simp) (List.mem_cons_of_mem _ (List.mem_map.mpr ⟨ancestorCaller, member, rfl⟩))
      layout ancestor hl ha function af binding ab hb hab home ah hm hah name an.symm direct ad (same.symm.trans ac.symm)
    exact current_frame_ne_caller p image a ir s related ancestorCaller member owners.1

theorem allocated_register_unique (p : Program) (candidate : AllocationCandidate)
    (valid : AllocationValid p candidate) (layout : FunctionFrame) (hl : layout ∈ candidate.frames)
    (left right : Home) (lm : left ∈ layout.homes) (rm : right ∈ layout.homes)
    (different : left ≠ right) (r : Fin 31) (lr : left.register = some r) : right.register ≠ some r := by
  have pairwise := (valid.2.2.1 layout hl).2.2.2.2.2.2.2.2.2
  have separate := pairwise_symmetric_mem layout.homes _ pairwise (fun a b rel q hq same => rel q same hq)
    left right lm rm different
  exact separate r lr

theorem encoded_register_write (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
    (function : layout.function = ir.frame.function) (bindings : BindingRel image a ir s ir.frame layout true)
    (binding : Binding) (hb : binding ∈ ir.frame.bindings) (home : Home) (hm : home ∈ layout.homes)
    (name : home.name = binding.decl.name) (_ty : home.ty = binding.decl.ty) (value : Value)
    (typed : binding.decl.ty.accepts value = true) (valueAt : s.machine.x 0 = valueBits value)
    (r : Fin 31) (register : home.register = some r)
    (located : Word.Located image (writeHomeCode layout home) s) :
    Word.Segment image s (Word.execute (writeHomeCode layout home) s) ∧
      DataRel p image a (withCell ir binding.cell value) (Word.execute (writeHomeCode layout home) s) := by
  obtain ⟨pc, related⟩ := data
  have direct := (allocated_register_bounds p image.allocation static.allocation layout hl home hm r register).2
  have code : writeHomeCode layout home = [move r 0] := by simp only [writeHomeCode, direct, Bool.false_eq_true, ite_false, register]
  let t := Word.execute (writeHomeCode layout home) s
  have memory : t.machine.mem = s.machine.mem := by simp [t, code, Word.execute_machine, move_correct]
  have initialized : t.initialized = s.initialized := by
    apply execute_no_stores
    intro i hi state
    rw [code] at hi
    have same := List.mem_singleton.mp hi
    subst i
    rfl
  have entry : t.entry = s.entry := Word.execute_entry _ _
  have moved : t.machine.x r = valueBits value := by simp [t, code, Word.execute_machine, move_correct, valueAt]
  have otherReg (q : Fin 31) (ne : q ≠ r) : t.machine.x q = s.machine.x q := by
    simp [t, code, Word.execute_machine, move_correct, write_reg_other, ne]
  have preserved := Word.reserved_execute (writeHomeCode layout home) s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image _ s located i hi))
  have callerBinding (caller : Caller) (hc : caller ∈ ir.callers) (l : FunctionFrame)
      (original : BindingRel image a ir s caller.frame l false) :
      BindingRel image a (withCell ir binding.cell value) t caller.frame l false := by
    intro other ho
    obtain ⟨h, hh, hn, ht, aliases, values⟩ := original other ho
    refine ⟨h, hh, hn, ht, ?_, ?_⟩
    · simpa only [withCell, memory, initialized, SlotInitialized, olderCallers] using aliases
    · intro observed cell
      have ne := direct_current_not_borrowed p candidate image static a ir (withPC s pc) related layout hl function
        binding hb home hm name direct caller hc other ho
      have old : ir.state.cells other.cell = some observed := by simpa only [withCell, State.setCell, ne, ite_false] using cell
      obtain ⟨accepted, stored⟩ := values observed old
      exact ⟨accepted, by simpa only [Bool.false_and, Bool.false_eq_true, ite_false, memory, initialized, SlotInitialized] using stored⟩
  have currentBinding : BindingRel image a (withCell ir binding.cell value) t ir.frame layout true := by
    intro other ho
    obtain ⟨h, hh, hn, ht, aliases, values⟩ := bindings other ho
    refine ⟨h, hh, hn, ht, ?_, ?_⟩
    · simpa only [withCell, memory, initialized, SlotInitialized, olderCallers] using aliases
    · intro observed cell
      by_cases sameCell : other.cell = binding.cell
      · have sameBinding := key_injective (·.cell) ir.frame.bindings related.frameShape.1.choose_spec.2.2.2.1
          other binding ho hb sameCell
        subst other
        have sameHome := home_name_unique p candidate image static ir ir.frame related.frameShape.1
          layout hl function h home hh hm (hn.trans name.symm)
        subst h
        have sameValue : value = observed := by simpa only [withCell, State.setCell, ite_true, Option.some.injEq] using cell
        subst observed
        refine ⟨typed, ?_⟩
        simpa only [register, direct, Option.isSome_some, Bool.true_and, Bool.not_false,
          ite_true, Option.getD_some] using moved
      · have old : ir.state.cells other.cell = some observed := by simpa only [withCell, State.setCell, sameCell, ite_false] using cell
        obtain ⟨accepted, stored⟩ := values observed old
        refine ⟨accepted, ?_⟩
        by_cases allocated : (true && h.register.isSome && !h.indirect) = true
        · simp only [allocated, ite_true] at stored ⊢
          cases hr : h.register with
          | none => simp [hr] at allocated
          | some q =>
            have different : h ≠ home := by
              intro same
              have names := frame_binding_names static ir related.frameShape.1
              have sameBinding := key_injective (·.decl.name) ir.frame.bindings names other binding ho hb
                (hn.symm.trans ((congrArg Home.name same).trans name))
              exact sameCell (congrArg Binding.cell sameBinding)
            have ne : q ≠ r := by
              intro equal
              exact allocated_register_unique p image.allocation static.allocation layout hl home h hm hh different.symm r register (by simpa only [equal] using hr)
            simpa only [hr, Option.getD_some, otherReg q ne] using stored
        · simp only [allocated, Bool.false_eq_true, ite_false, memory, initialized, SlotInitialized] at stored ⊢
          exact stored
  have bound := related.cellShape.1 ir.frame (by simp) binding hb
  change Word.Segment image s t ∧ DataRel p image a (withCell ir binding.cell value) t
  refine ⟨⟨_, rfl, located, Word.safe_of_no_access _ s (by
    intro i hi state
    rw [code] at hi
    have same := List.mem_singleton.mp hi
    subst i
    rfl)⟩, pc, ?_⟩
  refine {
    entryContract := by simpa only [withPC_entry, entry] using related.entryContract
    rawEntry := by simpa only [withPC_entry, entry] using related.rawEntry
    artifactEntry := by simpa only [withPC_entry, entry] using related.artifactEntry
    placed := by simpa only [withPC_mem, memory] using related.placed
    extent := related.extent
    snapshot := by simpa only [withPC_entry, entry] using related.snapshot
    publicMemory := by simpa only [withPC_mem, withCell, State.setCell, memory] using related.publicMemory
    publicInitialized := by simpa only [withPC_initialized, withCell, State.setCell, initialized] using related.publicInitialized
    current := ⟨layout, hl, function, currentBinding, ?_⟩
    callers := ?_
    control := related.control
    completeControl := related.completeControl
    suspendedControl := by simpa only [withPC_mem, withPC_initialized, withCell, memory, initialized] using related.suspendedControl
    frameShape := related.frameShape
    cellShape := cellShape_setCell p ir binding.cell value related.cellShape bound
    suspendedRegisters := by simpa only [withPC_initialized, withCell, initialized, SlotInitialized] using related.suspendedRegisters
    activeDistinct := related.activeDistinct
    savedLinks := ?_
    savedHost := by simpa only [withPC_mem, withPC_initialized, withPC_entry, memory, initialized, entry, SlotInitialized] using related.savedHost
    reserved := ?_
    constants := related.constants
    frameBase := preserved.2.1.trans related.frameBase
    stack := by
      change t.machine.sp = t.entry.machine.sp
      rw [entry]
      exact preserved.1.trans related.stack }
  · obtain ⟨actual, ha, hf, _, descriptor⟩ := related.current
    have same := layout_unique p candidate image static actual layout ha hl (hf.trans function.symm)
    subst actual
    simpa only [DescriptorRel, withPC_mem, withPC_initialized, withCell, memory, initialized, SlotInitialized] using descriptor
  · intro caller hc
    obtain ⟨l, hl, hf, bindings, descriptor⟩ := related.callers caller hc
    exact ⟨l, hl, hf, callerBinding caller hc l bindings,
      by simpa only [DescriptorRel, withPC_mem, withPC_initialized, memory, initialized, SlotInitialized] using descriptor⟩
  · rw [savedLinks_withPC]
    exact (savedLinks_memory_congr p image a s t _ _ memory initialized entry).mpr
      ((savedLinks_withPC p image a s pc _ _).mp related.savedLinks)
  · exact ⟨(preserved.2.2.1.trans related.reserved.1).trans (congrArg (fun e => e.machine.x 18) entry.symm),
      (preserved.2.2.2.1.trans related.reserved.2.1).trans (congrArg (fun e => e.machine.x 29) entry.symm),
      fun q lo hi => ((preserved.2.2.2.2 q lo hi).trans (related.reserved.2.2 q lo hi)).trans
        (congrArg (fun e => e.machine.v q) entry.symm)⟩

#print axioms encoded_register_write
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
