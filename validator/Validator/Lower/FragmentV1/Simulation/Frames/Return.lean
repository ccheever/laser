import Validator.Lower.FragmentV1.Simulation.Frames.ReloadExecution

/-!
[inferred] A nested frame cannot be the entry function: its saved-link chain
ends in the entry frame and active function names are distinct. Its actual
egress therefore restores only its own LR before RET, without host egress.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — use each function's saved incoming link for nested returns.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

theorem savedLinks_entry (p : Program) (image : Image) (a : EntryInput) (s : FragmentV1Machine.State)
    (frames : List Frame) (callers : List Caller) (links : SavedLinkRel p image a s frames callers) :
    p.entry.function ∈ frames.map (·.function) := by
  induction frames generalizing callers with
  | nil => cases callers <;> cases links
  | cons frame frames ih =>
    cases callers with
    | nil =>
      cases frames with
      | nil => simp only [List.map_cons, List.map_nil, List.mem_singleton]; exact links.1.symm
      | cons next frames => cases links
    | cons caller rest =>
      cases frames <;> exact List.mem_cons_of_mem _ (ih rest links.2)

theorem nested_not_entry (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (caller : Caller) (rest : List Caller) (callers : ir.callers = caller :: rest) :
    ir.frame.function ≠ p.entry.function := by
  have links := related.savedLinks
  rw [callers] at links
  have entry := savedLinks_entry p image a s ((caller :: rest).map (·.frame)) rest links.2
  have member : p.entry.function ∈ ir.callers.map (·.frame.function) := by
    simpa only [callers, List.map_map, Function.comp_def] using entry
  exact (List.pairwise_cons.mp related.activeDistinct).1 _ member

theorem nested_saved_link (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (caller : Caller) (rest : List Caller) (callers : ir.callers = caller :: rest) :
    ∃ layout ∈ image.allocation.frames, layout.function = ir.frame.function ∧
      SlotInitialized s (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)) ∧
      ∃ site ∈ image.calls, site.caller = caller.frame.function ∧ site.callee = ir.frame.function ∧
        site.continuation.matches caller.rest ∧
        s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)) 8 =
          a.imageBase + BitVec.ofNat 64 site.returnByte := by
  have links := related.savedLinks
  rw [callers] at links
  exact links.1

def nestedReturn (layout : FunctionFrame) : List Arm64.Instr :=
  compactMemoryAt true .x 30 6 (layout.offset + layout.savedLink) ++ [.branchReg 30 true]

theorem nestedReturn_recipe (layout : FunctionFrame) :
    ActionCode (do Certificate.slot true 30 layout layout.savedLink; Certificate.ins (.branchReg 30 true))
      (nestedReturn layout) :=
  action_sequence _ _ _ _ (action_memoryAt true .x 30 6 _) (action_instruction _)

theorem nestedReturn_mem (layout : FunctionFrame) (s : Arm64.State) :
    (Lower.execList (nestedReturn layout) s).mem = s.mem := by
  simp [nestedReturn, compactMemoryAt_load_mem]

theorem nestedReturn_other (layout : FunctionFrame) (s : Arm64.State) (r : Fin 31)
    (link : r ≠ 30) (scratch : r ≠ 17) :
    (Lower.execList (nestedReturn layout) s).x r = s.x r := by
  simpa [nestedReturn, ret_correct] using
    compactMemoryAt_load_other s .x 30 6 r (layout.offset + layout.savedLink) (by decide) link scratch

theorem nestedReturn_initialized (layout : FunctionFrame) (s : FragmentV1Machine.State) :
    (Word.execute (nestedReturn layout) s).initialized = s.initialized := by
  apply execute_no_stores
  intro i hi state
  rcases List.mem_append.mp hi with load | returned
  · exact compactLoad_no_stores 30 6 _ i load state
  · have same : i = .branchReg 30 true := List.mem_singleton.mp returned
    subst i
    rfl

theorem nestedReturn_pc (layout : FunctionFrame) (s : Arm64.State) :
    (Lower.execList (nestedReturn layout) s).pc =
      s.mem.readLE (s.x 6 + BitVec.ofNat 64 (layout.offset + layout.savedLink)) 8 := by
  simp [nestedReturn, Arm64.State.readX, compactMemoryAt_load, Arm64.Size.bytes]

theorem located_nestedReturn (image : Image) (s : FragmentV1Machine.State)
    (layout : FunctionFrame) (before after : List Arm64.Instr)
    (instructions : image.intentions = before ++ nestedReturn layout ++ after)
    (pc : s.machine.pc = s.entry.input.imageBase + BitVec.ofNat 64 (4 * before.length)) :
    Word.Located image (nestedReturn layout) s := by
  let loads := compactMemoryAt true .x 30 6 (layout.offset + layout.savedLink)
  have items : image.intentions = (before ++ loads) ++ (.branchReg 30 true :: after) := by
    simpa only [nestedReturn, loads, List.append_assoc, List.singleton_append] using instructions
  apply (Word.located_append image loads [.branchReg 30 true] s).mpr
  refine ⟨located_linear_append image s before loads (.branchReg 30 true :: after)
    (compactMemoryAt_linear _ _ _ _ _) (by simpa only [List.append_assoc] using items) pc, ?_⟩
  refine ⟨⟨(before ++ loads).length, ?_, ?_, ?_⟩, trivial⟩
  · simp only [items, List.length_append, List.length_cons]
    omega
  · rw [items, List.getElem?_append_right (by omega), Nat.sub_self]
    rfl
  · rw [Word.execute_machine, linear_pc loads s.machine (compactMemoryAt_linear _ _ _ _ _), pc]
    simpa only [List.length_append, Word.execute_entry] using advance_add s.entry.input.imageBase before.length loads.length

theorem encoded_nestedReturn (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames)
    (initialized : SlotInitialized s (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)))
    (target : Addr) (value : s.machine.mem.readLE
      (a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)) 8 = target)
    (before after : List Arm64.Instr)
    (instructions : image.intentions = before ++ nestedReturn layout ++ after)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length)) :
    ∃ t, t = Word.execute (nestedReturn layout) s ∧ Word.Segment image s t ∧
      t.machine.pc = target ∧ DataRel p image a ir t ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized ∧ t.entry = s.entry ∧
      t.machine.x 6 = s.machine.x 6 ∧ t.machine.sp = s.machine.sp ∧
      t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r := by
  have located := located_nestedReturn image s layout before after instructions
    (by simpa only [related.snapshot.1] using pc)
  have reserved := Word.reserved_execute (nestedReturn layout) s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image _ s located i hi))
  have memory : (Word.execute (nestedReturn layout) s).machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact nestedReturn_mem layout s.machine
  have init := nestedReturn_initialized layout s
  have entry := Word.execute_entry (nestedReturn layout) s
  refine ⟨Word.execute (nestedReturn layout) s, rfl, ⟨_, rfl, located, ?_⟩,
    ?_, ?_, memory, init, entry, reserved.2.1, reserved.1, reserved.2.2⟩
  · apply (Word.safe_append _ _ s).mpr
    refine ⟨compactSlot_safe p a s 30 _ true related.frameBase ?_ related.artifactEntry.frameNoWrap
      (allocation_slot_bound p image.allocation static.allocation layout member layout.savedLink ?_)
      (fun _ => initialized), Word.safe_of_no_access _ _ (by intro i hi state; have eq := List.mem_singleton.mp hi; subst i; rfl)⟩
    · rw [related.snapshot.2]
      exact privateFrameRegion_mem p a
    · simp [FunctionFrame.slots]
  · rw [Word.execute_machine, nestedReturn_pc, related.frameBase, value]
  · apply dataRel_readOnly p image a ir s _ related memory init entry ?_ reserved.2.1 reserved.1 reserved.2.2
    intro frame hf home hh r hr
    have bounds := (allocated_register_bounds p image.allocation static.allocation frame hf home hh r hr).1
    have link : r ≠ (30 : Fin 31) := by
      intro eq
      have eqv := congrArg Fin.val eq
      change r.val = 30 at eqv
      omega
    have scratch : r ≠ (17 : Fin 31) := by
      intro eq
      have eqv := congrArg Fin.val eq
      change r.val = 17 at eqv
      omega
    rw [Word.execute_machine]
    exact nestedReturn_other layout s.machine r link scratch

#print axioms nested_not_entry
#print axioms encoded_nestedReturn

end Validator.Lower.FragmentV1.Simulation.Frames
