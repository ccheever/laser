import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.CellData
import S4Homes.Recipe.CallRows.ReturnResume.CopyEffect
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.WriteHome

/-!
[observed] Port of S3's single-copy assembly with full-width destination effects.
All aliases update together; suspended-register initialization is preserved.
-- @ref LLP 0002.003#118-s4-the-route — result copies initialize arbitrary backing.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Machine Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Frames.ReturnResume
set_option backward.isDefEq.respectTransparency false
theorem write_binding_home (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : S4Homes.StateRel p image a ir s) (ctx : Context) (context : CallRows.ContextAt p image ir ctx)
    (name : Name) (home : Home) (lookup : contextHome ctx name = .ok home)
    (value : Value) (state : Showcase.FragmentV1.State) (written : ir.frame.write ir.state name value = .ok state) :
    ∃ binding, binding ∈ ir.frame.bindings ∧ home.name = binding.decl.name ∧
      home.ty.accepts value = true ∧ state = ir.state.setCell binding.cell value ∧
      (home.indirect = true → SlotInitialized s (homeAddress a ctx.frame home) ∧
        ∃ caller ∈ olderCallers ir ir.frame, ∃ ancestor ∈ image.allocation.frames,
          ancestor.function = caller.frame.function ∧ ∃ ah ∈ ancestor.homes,
            ah.indirect = false ∧ ah.register = none ∧ ah.ty = home.ty ∧
            (if home.indirect then s.machine.mem.readLE (homeAddress a ctx.frame home) 8 else homeAddress a ctx.frame home) = homeAddress a ancestor ah ∧
            ∃ b ∈ caller.frame.bindings, b.decl.name = ah.name ∧ b.cell = binding.cell) := by
  obtain ⟨binding, _, bound, bindingName, typed, stateEq⟩ := write_effect ir.frame ir.state state name value written
  obtain ⟨layout, member, function, bindings, _⟩ := related.current
  have contextMember := context.2.2.2.2.2.1
  have contextFunction := context.2.2.2.2.2.2.1
  have sameLayout := layout_unique p candidate image static layout ctx.frame member contextMember
    (function.trans contextFunction.symm)
  subst layout
  obtain ⟨actualHome, actualMember, actualName, actualTy, aliases, _⟩ := bindings binding bound
  have homeFacts := contextHome_member p image ir ctx context name home lookup
  have homeEq := home_name_unique p candidate image static ir ir.frame related.frameShape.1 ctx.frame
    contextMember contextFunction actualHome home actualMember homeFacts.1
    (actualName.trans (bindingName.trans homeFacts.2.symm))
  subst actualHome
  exact ⟨binding, bound, actualName, actualTy.symm ▸ typed, stateEq, aliases⟩

theorem copy_result_write (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (homes : HomeLaws) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : R3.DataRel p image a ir s) (ctx : Context) (context : CallRows.ContextAt p image ir ctx)
    (callee : FunctionFrame) (calleeMember : callee ∈ image.allocation.frames)
    (name : Name) (home : Home) (lookup : contextHome ctx name = .ok home)
    (offset : Nat) (resultMember : offset ∈ callee.results) (value : Value) (state : Showcase.FragmentV1.State)
    (written : ir.frame.write ir.state name value = .ok state)
    (resultInit : SlotInitialized s (a.frames + BitVec.ofNat 64 (callee.offset + offset)))
    (resultValue : s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = valueBits value)
    (located : Word.Located image (copyResult (callee.offset + offset) ctx.frame home) s) :
    ∃ t, t = Word.execute (copyResult (callee.offset + offset) ctx.frame home) s ∧ Word.Segment image s t ∧
      R3.DataRel p image a {ir with state} t ∧
      ∀ other ∈ callee.results, SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + other)) := by
  obtain ⟨ghost, related⟩ := data
  have contextMember := context.2.2.2.2.2.1
  have contextFunction := context.2.2.2.2.2.2.1
  have homeFacts := contextHome_member p image ir ctx context name home lookup
  have scalar := home_scalar p candidate image static ctx.frame contextMember home homeFacts.1
  obtain ⟨binding, bound, homeName, typed, stateEq, aliases⟩ :=
    write_binding_home p candidate image static a ir (withPC s ghost) related ctx context name home lookup value state written
  have base : s.machine.x 6 = a.frames := related.frameBase
  have region : frameRegion p a ∈ s.entry.regions := by
    rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact privateFrameRegion_mem p a
  have homeInit : home.indirect = true → SlotInitialized s (homeAddress a ctx.frame home) :=
    fun indirect => (aliases indirect).1
  have writable (indirect : home.indirect = true) : AccessAllowed s
      ⟨false, s.machine.mem.readLE (homeAddress a ctx.frame home) 8, 8⟩ := by
    obtain ⟨_, caller, _, ancestor, ancestorMember, _, ah, ahMember, _, _, _, address, _⟩ := aliases indirect
    have address' : s.machine.mem.readLE (homeAddress a ctx.frame home) 8 = homeAddress a ancestor ah := by
      simpa only [indirect, ite_true, withPC] using address
    rw [address']
    exact slot_access p a s (ancestor.offset + ah.offset) false base region related.artifactEntry.frameNoWrap
      (allocation_slot_bound p image.allocation static.allocation ancestor ancestorMember ah.offset
        (home_is_slot ancestor ah ahMember)) (by simp)
  let code := copyResult (callee.offset + offset) ctx.frame home
  let t := Word.execute code s
  have segment : Word.Segment image s t := ⟨code, rfl, located,
    copyResult_safe p a s _ ctx.frame home base region related.artifactEntry.frameNoWrap
      (allocation_slot_bound p image.allocation static.allocation callee calleeMember offset
        (by simp [FunctionFrame.slots, resultMember]))
      (allocation_slot_bound p image.allocation static.allocation ctx.frame contextMember home.offset
        (home_is_slot ctx.frame home homeFacts.1)) resultInit homeInit writable⟩
  have reserved := Word.reserved_execute code s (fun instruction member =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 instruction (Word.located_member image code s located instruction member))
  have otherRegister (q : Fin 31) (bounds : 9 ≤ q.val ∧ q.val ≤ 15 ∨ 19 ≤ q.val ∧ q.val ≤ 28)
      (nondestination : home.indirect = false → home.register ≠ some q) : t.machine.x q = s.machine.x q := by
    have nonzero : q ≠ 0 := by
      intro equal
      have val := congrArg Fin.val equal
      change q.val = 0 at val
      omega
    have nonpointer : q ≠ 16 := by
      intro equal
      have val := congrArg Fin.val equal
      change q.val = 16 at val
      omega
    have nonscratch : q ≠ 17 := by
      intro equal
      have val := congrArg Fin.val equal
      change q.val = 17 at val
      omega
    change (Word.execute code s).machine.x q = _
    rw [Word.execute_machine]
    exact copyResult_other s.machine _ ctx.frame home q scalar nonzero nonpointer nonscratch nondestination
  refine ⟨t, rfl, segment, ?_, ?_⟩
  all_goals
    by_cases memoryDestination : home.indirect = true ∨ home.register = none
    · obtain ⟨owner, ownerMemory⟩ := memory_cell_owner image a ir s ctx.frame contextMember contextFunction
        binding bound home homeFacts.1 homeName memoryDestination aliases
      have effect := copyResult_memory homes a s (callee.offset + offset) ctx.frame home value base
        resultValue memoryDestination
      have bits : t.machine.mem.readLE (resultTarget a s ctx.frame home) 8 = valueBits value := by
        change (Word.execute code s).machine.mem.readLE _ 8 = _
        rw [effect.1]
        exact readLE_writeLE _ _ 8 _ (by decide)
      have initialized : SlotInitialized t (resultTarget a s ctx.frame home) := effect.2
      have footprint : StoreFrame s t (resultTarget a s ctx.frame home) := copyResult_storeFrame a s _ ctx.frame home base scalar
      have registers : ∀ layout ∈ image.allocation.frames, ∀ otherHome ∈ layout.homes, ∀ q,
          otherHome.register = some q → t.machine.x q = s.machine.x q := by
        intro layout member otherHome homeMember q register
        apply otherRegister q (allocated_register_bounds p image.allocation static.allocation layout member otherHome homeMember q register).1
        intro direct
        have memory : home.register = none := memoryDestination.resolve_left (by simp [direct])
        simp [memory]
      first
      | (have updated := dataRel_setCell_memory p candidate image static a ir (withPC s ghost) t related
          binding.cell home.ty _ value owner ownerMemory typed initialized
          (scalar_read_of_bits home.ty value t.machine.mem _ scalar typed bits) bits footprint
          (Word.execute_entry code s) registers reserved.2.1 reserved.1 reserved.2.2
         simpa only [withCell, stateEq] using updated)
      | (have slots := slotsExcept_of_storeFrame p image.allocation static.allocation a s t owner.layout owner.member
          owner.home owner.homeMember related.artifactEntry.frameNoWrap (by simpa only [owner.address] using footprint)
         intro other otherMember
         exact result_slotSame p image.allocation static.allocation a owner.layout owner.member owner.home owner.homeMember
           s t slots callee calleeMember other otherMember)
    · have direct : home.indirect = false := Bool.eq_false_iff.mpr (fun h => memoryDestination (Or.inl h))
      cases register : home.register with
      | none => exact False.elim (memoryDestination (Or.inr register))
      | some r =>
        let owner : CellAddress image a ir binding.cell home.ty (homeAddress a ctx.frame home) :=
          ⟨ir.frame, by simp, ctx.frame, contextMember, contextFunction, binding, bound, rfl,
            home, homeFacts.1, homeName, rfl, direct, rfl⟩
        have raw := copyResult_register s.machine (callee.offset + offset) ctx.frame home r direct register
        have memory : t.machine.mem = s.machine.mem := by
          change (Word.execute code s).machine.mem = _
          rw [Word.execute_machine]
          exact raw.2
        have initialized : t.initialized = s.initialized := copyResult_register_initialized _ ctx.frame home s r direct register
        have writtenRegister : t.machine.x r = valueBits value := by
          change (Word.execute code s).machine.x r = _
          rw [Word.execute_machine]
          exact raw.1.trans (by simpa only [base] using resultValue)
        have registers (q : Fin 31) (bounds : 9 ≤ q.val ∧ q.val ≤ 15 ∨ 19 ≤ q.val ∧ q.val ≤ 28)
            (different : q ≠ r) : t.machine.x q = s.machine.x q := by
          apply otherRegister q bounds
          intro _ equal
          exact different (Option.some.inj (equal.symm.trans register))
        first
        | (have updated := dataRel_setCell_register p candidate image static a ir (withPC s ghost) t related
            binding.cell home.ty _ value owner rfl r register typed memory initialized (Word.execute_entry code s)
            writtenRegister registers reserved.2.1 reserved.1 reserved.2.2
           simpa only [withCell, stateEq] using updated)
        | (intro other otherMember
           exact ⟨congrArg (fun m : Mem => m.readLE _ 8) memory, fun j _ => congrFun initialized _⟩)


#print axioms copy_result_write
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
