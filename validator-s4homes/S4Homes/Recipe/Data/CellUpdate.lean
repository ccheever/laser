import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.CellAddress

/-!
[observed] Syntax port of `S4Homes/R3/Data/CellUpdate.lean` to the atomic recipe builder.

[inferred] A memory result write updates every source alias of the same cell,
while unrelated cells retain their old relation. The premises are byte/slot,
register, and typed-value facts for one actual write; no recipeStatement or callee
execution is assumed.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — transport one canonical result write through all borrowed aliases.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem bindingRel_setCell (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Recipe.Static atomicWide p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr) (value : Value)
    (owner : CellAddress image a ir cell ty addr) (ownerMemory : owner.home.register = none)
    (typed : ty.accepts value = true) (initialized : SlotInitialized t addr)
    (read : ty.read t.machine.mem addr = value) (bits : t.machine.mem.readLE addr 8 = valueBits value)
    (others : ∀ other otherTy target, other ≠ cell →
      CellAddress image a ir other otherTy target → SlotSame s t target)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (pointers : ∀ home ∈ layout.homes, home.indirect = true → SlotSame s t (homeAddress a layout home))
    (registers : ∀ home ∈ layout.homes, ∀ r, home.register = some r → t.machine.x r = s.machine.x r)
    (flag : Bool) (bindings : BindingRel image a ir s frame layout flag) :
    BindingRel image a (withCell ir cell value) t frame layout flag := by
  intro binding hb
  obtain ⟨home, hm, name, homeTy, aliases, values⟩ := bindings binding hb
  obtain ⟨location⟩ := binding_cell_address image a ir s frame active layout member function binding hb home hm name aliases
  have targetEq : resultTarget a t layout home = resultTarget a s layout home := by
    cases indirect : home.indirect with
    | false => simp only [resultTarget, indirect, Bool.false_eq_true, ite_false]
    | true => simp only [resultTarget, indirect, ite_true, (pointers home hm indirect).1]
  refine ⟨home, hm, name, homeTy, ?_, ?_⟩
  · intro indirect
    obtain ⟨oldInit, caller, older, ancestor, ha, function, ah, hah, direct, memory, aty, address, b⟩ := aliases indirect
    refine ⟨slotSame_initialized s t _ (pointers home hm indirect) oldInit,
      caller, older, ancestor, ha, function, ah, hah, direct, memory, aty, ?_, b⟩
    simpa only [(pointers home hm indirect).1] using address
  · intro observed observedCell
    by_cases sameCell : binding.cell = cell
    · have observedValue : value = observed := by
        simpa only [withCell, State.setCell, sameCell, ite_true, Option.some.injEq] using observedCell
      subst observed
      have ownerAt : CellAddress image a ir binding.cell ty addr := sameCell.symm ▸ owner
      obtain ⟨target, typeEq⟩ := cell_address_unique p candidate image static a ir s related
        binding.cell home.ty ty (resultTarget a s layout home) addr location ownerAt
      have type : binding.decl.ty = ty := homeTy.symm.trans typeEq
      refine ⟨type.symm ▸ typed, ?_⟩
      by_cases allocated : (flag && home.register.isSome && !home.indirect) = true
      · have direct : home.indirect = false := by
          simpa only [Bool.not_eq_true'] using (Bool.and_eq_true_iff.mp allocated).2
        have homes := (direct_owner_home_unique p candidate image static a ir s related frame owner.frame active owner.active
          layout owner.layout member owner.member function owner.function binding owner.binding hb owner.bound
          home owner.home hm owner.homeMember name owner.name direct owner.direct (sameCell.trans owner.sameCell.symm)).2
        have none : home.register = none := homes ▸ ownerMemory
        simp only [none, Option.isSome_none, Bool.and_false, Bool.false_and, Bool.false_eq_true] at allocated
      · simp only [allocated, Bool.false_eq_true, ite_false]
        change SlotInitialized t (resultTarget a t layout home) ∧
          binding.decl.ty.read t.machine.mem (resultTarget a t layout home) = value ∧
          t.machine.mem.readLE (resultTarget a t layout home) 8 = valueBits value
        rw [targetEq, target, type]
        exact ⟨initialized, read, bits⟩
    · have oldCell : ir.state.cells binding.cell = some observed := by
        simpa only [withCell, State.setCell, sameCell, ite_false] using observedCell
      obtain ⟨accepted, stored⟩ := values observed oldCell
      refine ⟨accepted, ?_⟩
      by_cases allocated : (flag && home.register.isSome && !home.indirect) = true
      · simp only [allocated, ite_true] at stored ⊢
        cases register : home.register with
        | none => simp [register] at allocated
        | some r =>
          simp only [register, Option.getD_some] at stored ⊢
          exact (registers home hm r register).trans stored
      · simp only [allocated, Bool.false_eq_true, ite_false] at stored ⊢
        have same := others binding.cell home.ty (resultTarget a s layout home) sameCell location
        change SlotInitialized t (resultTarget a t layout home) ∧
          binding.decl.ty.read t.machine.mem (resultTarget a t layout home) = observed ∧
          t.machine.mem.readLE (resultTarget a t layout home) 8 = valueBits observed
        rw [targetEq]
        have scalar : binding.decl.ty ≠ .lane128 := homeTy ▸ home_scalar p candidate image static layout member home hm
        exact ⟨slotSame_initialized s t _ same stored.1,
          (slotSame_read s t _ same binding.decl.ty scalar).trans stored.2.1, same.1.trans stored.2.2⟩

#print axioms bindingRel_setCell

end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
