import Validator.Lower.FragmentV1.Exit
import Validator.Lower.FragmentV1.Simulation.Boundary.Capture
import Validator.Lower.FragmentV1.Simulation.Boundary.Runtime

/-!
[inferred] Root egress for arbitrary checked frame offsets, using the same
compact loads as the certificate. This includes the external RET, result
registers, all ten host saves and the raw-entry link.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — the actual egress establishes every completion monitor.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

def reload (slots : List RegisterSlot) : List Arm64.Instr :=
  slots.flatMap fun slot => compactMemoryAt true .x slot.1 6 slot.2

theorem reload_cons (slot : RegisterSlot) (slots : List RegisterSlot) :
    reload (slot::slots) = compactMemoryAt true .x slot.1 6 slot.2 ++ reload slots := rfl

theorem reload_mem (slots : List RegisterSlot) (s : Arm64.State) :
    (Lower.execList (reload slots) s).mem = s.mem := by
  induction slots generalizing s with
  | nil => rfl
  | cons slot slots ih =>
    rw [reload_cons, Lower.execList_append, ih]
    exact compactMemoryAt_load_mem _ _ _ _ _ (by decide)

theorem reload_other (slots : List RegisterSlot) (s : Arm64.State) (r : Fin 31)
    (hr : r ≠ 17) (hd : ∀ slot ∈ slots, r ≠ slot.1) :
    (Lower.execList (reload slots) s).x r = s.x r := by
  induction slots generalizing s with
  | nil => rfl
  | cons slot slots ih =>
    rw [reload_cons, Lower.execList_append, ih _ (fun slot hm => hd slot (by simp [hm]))]
    exact compactMemoryAt_load_other _ _ _ _ _ _ (by decide) (hd slot (by simp)) hr

theorem reload_value (slots : List RegisterSlot) (s : Arm64.State) (base : Addr)
    (hb : s.x 6 = base) (hn : ∀ slot ∈ slots, slot.1 ≠ 6 ∧ slot.1 ≠ 17)
    (hd : slots.Pairwise (fun x y => x.1 ≠ y.1))
    (slot : RegisterSlot) (hm : slot ∈ slots) :
    (Lower.execList (reload slots) s).x slot.1 = s.mem.readLE (base+BitVec.ofNat 64 slot.2) 8 := by
  induction slots generalizing s with
  | nil => simp at hm
  | cons head slots ih =>
    obtain ⟨hfirst,hrest⟩ := List.pairwise_cons.mp hd
    rcases List.mem_cons.mp hm with rfl | hm
    · rw [reload_cons, Lower.execList_append,
        reload_other _ _ slot.1 (hn slot (by simp)).2 hfirst]
      simpa only [hb, Arm64.Size.bytes, BitVec.setWidth_eq] using
        compactMemoryAt_load s .x slot.1 6 slot.2 (by decide) (by decide)
    · rw [reload_cons, Lower.execList_append]
      rw [ih _ ((compactMemoryAt_load_other _ _ _ _ _ _ (by decide)
        (Ne.symm (hn head (by simp)).1) (by decide)).trans hb)
        (fun slot hm => hn slot (by simp [hm])) hrest hm]
      rw [compactMemoryAt_load_mem _ _ _ _ _ (by decide)]

theorem initialized_of_no_writes (code : List Arm64.Instr) (s : FragmentV1Machine.State)
    (hw : ∀ i ∈ code, ∀ state addr, written i state addr = false) :
    (Word.execute code s).initialized = s.initialized := by
  induction code generalizing s with
  | nil => rfl
  | cons i code ih =>
    rw [Word.execute, ih _ (fun j hm => hw j (by simp [hm]))]
    funext addr
    simp only [Word.exec, hw i (by simp), Bool.or_false]

theorem compactLoad_no_writes (r : Fin 31) (off : Nat) :
    ∀ i ∈ compactMemoryAt true .x r 6 off, ∀ state addr, written i state addr = false := by
  unfold compactMemoryAt compactAddress compactConstant widePart
  split <;> try { split } <;> try { split } <;> try { split }
  all_goals
    intro i hi state addr
    simp only [List.mem_append, List.mem_cons, List.not_mem_nil, or_false] at hi
    repeat' first
      | (rcases hi with hi | hi)
      | (rcases hi with ⟨_,hi⟩)
      | (subst i; simp [written, Arm64.Conformance.stores])
    all_goals simp [written, Arm64.Conformance.stores] at *
  all_goals simp_all [Recipe.add]

theorem reload_initialized (slots : List RegisterSlot) (s : FragmentV1Machine.State) :
    (Word.execute (reload slots) s).initialized = s.initialized := by
  apply initialized_of_no_writes
  intro i hi state addr
  obtain ⟨slot, _, hi⟩ := List.mem_flatMap.mp hi
  exact compactLoad_no_writes slot.1 slot.2 i hi state addr

def egress (results : Fin 3 → Nat) (link : Nat) : List Arm64.Instr :=
  reload (exitSlots results link) ++ [.branchReg 30 true]

theorem exitSlots_no_scratch (results : Fin 3 → Nat) (link : Nat) :
    ∀ slot ∈ exitSlots results link, slot.1 ≠ 6 ∧ slot.1 ≠ 17 := by
  have hregs : ∀ r ∈ exitRegisters, r ≠ (6 : Fin 31) ∧ r ≠ 17 := by decide
  intro slot hm
  apply hregs slot.1
  rw [← exitSlots_registers results link]
  exact List.mem_map.mpr ⟨slot, hm, rfl⟩

theorem egress_value (s : Arm64.State) (results : Fin 3 → Nat) (link : Nat)
    (slot : RegisterSlot) (hm : slot ∈ exitSlots results link) :
    (Lower.execList (egress results link) s).x slot.1 =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 slot.2) 8 := by
  simpa only [egress, Lower.execList_append, Lower.execList_cons, Lower.execList_nil,
    Arm64.exec, Arm64.State.readX] using
    reload_value (exitSlots results link) s _ rfl (exitSlots_no_scratch results link)
      (exitSlots_distinct results link) slot hm

theorem egress_link (s : Arm64.State) (results : Fin 3 → Nat) (link : Nat) :
    (Lower.execList (egress results link) s).pc =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 link) 8 := by
  have hx := reload_value (exitSlots results link) s _ rfl (exitSlots_no_scratch results link)
    (exitSlots_distinct results link) (30,link) (by simp [exitSlots])
  simpa [egress, Arm64.State.readX] using hx

theorem egress_mem (s : Arm64.State) (results : Fin 3 → Nat) (link : Nat) :
    (Lower.execList (egress results link) s).mem = s.mem := by
  simp [egress, reload_mem]

theorem egress_initialized (s : FragmentV1Machine.State) (results : Fin 3 → Nat) (link : Nat) :
    (Word.execute (egress results link) s).initialized = s.initialized := by
  rw [egress, Word.execute_append]
  calc
    _ = (Word.execute (reload (exitSlots results link)) s).initialized := by
      apply initialized_of_no_writes
      intro i hi state addr
      have he : i = .branchReg 30 true := List.mem_singleton.mp hi
      subst i
      simp [written, Arm64.Conformance.stores]
    _ = _ := reload_initialized _ _

theorem egress_observation (image : Image) (a : EntryInput) (s : FragmentV1Machine.State)
    (results : Fin 3 → Nat) (link : Nat) (values : Fin 3 → Addr) (o : Observation)
    (hv : ∀ j, s.machine.mem.readLE (s.machine.x 6+BitVec.ofNat 64 (results j)) 8 = values j)
    (ho : observeChecked a s.machine.mem s.initialized
      (values 0).toNat (values 1).toNat (values 2).toNat = some o) :
    image.machine.observation a (Word.execute (egress results link) s) = some o := by
  change observeChecked a (Word.execute (egress results link) s).machine.mem
    (Word.execute (egress results link) s).initialized
    ((Word.execute (egress results link) s).machine.x 0).toNat
    ((Word.execute (egress results link) s).machine.x 1).toNat
    ((Word.execute (egress results link) s).machine.x 2).toNat = some o
  rw [egress_initialized, Word.execute_machine, egress_mem]
  have h0 := (egress_value s.machine results link _ (exitSlots_result results link 0)).trans (hv 0)
  have h1 := (egress_value s.machine results link _ (exitSlots_result results link 1)).trans (hv 1)
  have h2 := (egress_value s.machine results link _ (exitSlots_result results link 2)).trans (hv 2)
  change (Lower.execList (egress results link) s.machine).x 0 = values 0 at h0
  change (Lower.execList (egress results link) s.machine).x 1 = values 1 at h1
  change (Lower.execList (egress results link) s.machine).x 2 = values 2 at h2
  rw [h0,h1,h2]
  exact ho

theorem egress_completion (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (results : Fin 3 → Nat)
    (values : Fin 3 → Addr) (o : Observation)
    (hp : ImagePlacement p image) (hr : DataRel p image a ir s) (hcall : ir.callers = [])
    (hv : ∀ j, s.machine.mem.readLE (s.machine.x 6+BitVec.ofNat 64 (results j)) 8 = values j)
    (ho : observeChecked a s.machine.mem s.initialized
      (values 0).toNat (values 1).toNat (values 2).toNat = some o)
    (hlocated : ∀ layout ∈ image.allocation.frames, layout.function = ir.frame.function →
      Word.Located image (egress results (layout.offset+layout.savedLink)) s)
    (hsafe : ∀ layout ∈ image.allocation.frames, layout.function = ir.frame.function →
      Word.Safe (egress results (layout.offset+layout.savedLink)) s) :
    MachineCompletion image a s o := by
  obtain ⟨pc,h⟩ := hr
  have hb : s.machine.x 6 = a.frames := h.frameBase
  have hsaved : SavedLinkRel p image a s [ir.frame] [] := by
    simpa only [hcall, List.map_nil, savedLinks_withPC] using h.savedLinks
  obtain ⟨_, layout, hl, hf, _, hlink⟩ := hsaved
  let code := egress results (layout.offset+layout.savedLink)
  have hloc : Word.Located image code s := hlocated layout hl hf
  have hpres := Word.reserved_execute code s (fun i hi =>
    hp.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s hloc i hi))
  have link : (Word.execute code s).machine.x 30 = s.entry.machine.x 30 := by
    rw [Word.execute_machine]
    exact (egress_value s.machine results (layout.offset+layout.savedLink) (30,layout.offset+layout.savedLink) (by simp [exitSlots])).trans
      (by simpa only [hb] using hlink)
  have host : ∀ j : Fin 10, (Word.execute code s).machine.x ⟨19+j.val,by omega⟩ =
      s.entry.machine.x ⟨19+j.val,by omega⟩ := by
    intro j
    rw [Word.execute_machine]
    exact (egress_value s.machine results _ _ (exitSlots_host results _ j)).trans
      (by simpa only [hb, withPC_mem, withPC_entry] using (h.savedHost j.val j.isLt).2)
  have habi : ABIFrame s.entry.machine (Word.execute code s).machine :=
    abi_of_restored s _ h.stack h.reserved
      ⟨hpres.1,hpres.2.2.1,hpres.2.2.2.1,hpres.2.2.2.2⟩ link host
  have hpc : (Word.execute code s).machine.pc = s.entry.machine.x 30 := by
    rw [Word.execute_machine]
    exact (egress_link s.machine results _).trans (by simpa only [hb] using hlink)
  exact dataRel_completion_of_located p image a ir s code o hp ⟨pc,h⟩ hloc (hsafe layout hl hf)
    hpc (egress_observation image a s results _ values o hv ho) habi

#print axioms egress_value
#print axioms egress_initialized
#print axioms egress_observation
#print axioms egress_completion
end Validator.Lower.FragmentV1.Simulation.Boundary
