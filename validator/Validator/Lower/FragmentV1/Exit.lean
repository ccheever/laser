import Validator.Lower.FragmentV1.Egress
import Validator.Lower.FragmentV1.Paths

/-!
[inferred] Integrated root egress: result copies to x0–x2, restoration of
x19–x28 and incoming x30, and RET. Offsets are absolute relative to x6, as in
B2's direct eight-byte slot recipes for the 25,904-byte image.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — one actual egress establishes the full ABI and return convention.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

def exitSlots (results : Fin 3 → Nat) (link : Nat) : List RegisterSlot :=
  [(0, results 0), (1, results 1), (2, results 2)] ++ hostSlots ++ [(30, link)]

def rootExit (results : Fin 3 → Nat) (link : Nat) : List Arm64.Instr :=
  restoreSlots (exitSlots results link) ++ [.branchReg 30 true]

def exitRegisters : List (Fin 31) :=
  [0,1,2] ++ hostSlots.map (·.1) ++ [30]

theorem exitSlots_registers (results : Fin 3 → Nat) (link : Nat) :
    (exitSlots results link).map (·.1) = exitRegisters := by
  simp [exitSlots, exitRegisters]

theorem exitSlots_distinct (results : Fin 3 → Nat) (link : Nat) :
    (exitSlots results link).Pairwise (fun x y => x.1 ≠ y.1) := by
  have h : exitRegisters.Pairwise Ne := by decide
  rw [← exitSlots_registers results link] at h
  exact List.pairwise_map.mp h

theorem exitSlots_reserved (results : Fin 3 → Nat) (link : Nat) :
    ∀ slot ∈ exitSlots results link, slot.1 ≠ (6 : Fin 31) ∧
      slot.1 ≠ (18 : Fin 31) ∧ slot.1 ≠ (29 : Fin 31) := by
  have h : ∀ r ∈ exitRegisters, r ≠ (6 : Fin 31) ∧ r ≠ 18 ∧ r ≠ 29 := by decide
  intro slot hs
  apply h slot.1
  rw [← exitSlots_registers results link]
  exact List.mem_map.mpr ⟨slot, hs, rfl⟩

theorem exitSlots_nonbase (results : Fin 3 → Nat) (link : Nat) :
    ∀ slot ∈ exitSlots results link, slot.1 ≠ (6 : Fin 31) :=
  fun slot hs => (exitSlots_reserved results link slot hs).1

theorem exitSlots_result (results : Fin 3 → Nat) (link : Nat) (j : Fin 3) :
    (⟨j.val, by omega⟩, results j) ∈ exitSlots results link := by
  have h : j = 0 ∨ j = 1 ∨ j = 2 := by omega
  rcases h with rfl | rfl | rfl <;> simp [exitSlots]

theorem exitSlots_host (results : Fin 3 → Nat) (link : Nat) (j : Fin 10) :
    (⟨19+j.val, by omega⟩, 8*j.val) ∈ exitSlots results link := by
  apply List.mem_append_left
  apply List.mem_append_right
  exact List.mem_map.mpr ⟨j, List.mem_finRange j, rfl⟩

theorem rootExit_result (s : Arm64.State) (results : Fin 3 → Nat) (link : Nat) (j : Fin 3) :
    (Lower.execList (rootExit results link) s).x ⟨j.val, by omega⟩ =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 (results j)) 8 := by
  simpa [rootExit, Arm64.State.readX] using
    restoreSlots_value (exitSlots results link) s (s.x 6) rfl
      (exitSlots_nonbase results link) (exitSlots_distinct results link)
      (⟨j.val, by omega⟩, results j) (exitSlots_result results link j)

theorem rootExit_host (s : Arm64.State) (results : Fin 3 → Nat) (link : Nat) (j : Fin 10) :
    (Lower.execList (rootExit results link) s).x ⟨19+j.val, by omega⟩ =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 (8*j.val)) 8 := by
  simpa [rootExit, Arm64.State.readX] using
    restoreSlots_value (exitSlots results link) s (s.x 6) rfl
      (exitSlots_nonbase results link) (exitSlots_distinct results link)
      (⟨19+j.val, by omega⟩, 8*j.val) (exitSlots_host results link j)

theorem rootExit_link (s : Arm64.State) (results : Fin 3 → Nat) (link : Nat) :
    (Lower.execList (rootExit results link) s).x 30 =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 link) 8 ∧
    (Lower.execList (rootExit results link) s).pc =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 link) 8 := by
  have h := restoreSlots_value (exitSlots results link) s (s.x 6) rfl
    (exitSlots_nonbase results link) (exitSlots_distinct results link)
    (30, link) (by simp [exitSlots])
  simpa [rootExit, Arm64.State.readX] using And.intro h h

theorem rootExit_mem (s : Arm64.State) (results : Fin 3 → Nat) (link : Nat) :
    (Lower.execList (rootExit results link) s).mem = s.mem := by
  simp [rootExit, restoreSlots_mem]

theorem load_reserved (r : Fin 31) (off : Nat)
    (h6 : r ≠ 6) (h18 : r ≠ 18) (h29 : r ≠ 29) :
    ReservedInstruction (.memory true .x (reg r) (reg 6) (.offset (BitVec.ofNat 64 off))) := by
  intro s
  rw [load_offset _ _ _ _ _ (by decide)]
  refine ⟨by simp, ?_, ?_, ?_, ?_⟩
  · exact write_reg_other s r 6 _ (Ne.symm h6)
  · exact write_reg_other s r 18 _ (Ne.symm h18)
  · exact write_reg_other s r 29 _ (Ne.symm h29)
  · intro q _ _
    simp [Arm64.State.writeX, r.isLt]

theorem rootExit_reserved (results : Fin 3 → Nat) (link : Nat) :
    ∀ i ∈ rootExit results link, ReservedInstruction i := by
  intro i hi
  rcases List.mem_append.mp hi with hload | hret
  · obtain ⟨slot, hs, rfl⟩ := List.mem_map.mp hload
    have hr := exitSlots_reserved results link slot hs
    exact load_reserved slot.1 slot.2 hr.1 hr.2.1 hr.2.2
  · have hi : i = .branchReg 30 true := List.mem_singleton.mp hret
    subst i
    intro s
    exact ⟨rfl, rfl, rfl, rfl, by intros; rfl⟩

theorem rootExit_initialized (s : FragmentV1Machine.State) (results : Fin 3 → Nat) (link : Nat) :
    (Word.execute (rootExit results link) s).initialized = s.initialized := by
  suffices ∀ slots : List RegisterSlot,
      (Word.execute (restoreSlots slots ++ [.branchReg 30 true]) s).initialized = s.initialized by
    exact this _
  intro slots
  induction slots generalizing s with
  | nil =>
    funext addr
    simp [restoreSlots, Word.execute, Word.exec, written, Arm64.Conformance.stores]
  | cons slot slots ih =>
    rw [restoreSlots_cons, List.cons_append, Word.execute]
    rw [ih]
    exact load_initialization _ _ _ _ _

/-- This includes the actual RET, rather than merely restoring saved slots. -/
theorem rootExit_abi (s : FragmentV1Machine.State) (results : Fin 3 → Nat) (link : Nat)
    (hstack : s.machine.sp = s.entry.machine.sp)
    (hreserved : s.machine.x 18 = s.entry.machine.x 18 ∧ s.machine.x 29 = s.entry.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → s.machine.v r = s.entry.machine.v r)
    (hlink : s.machine.mem.readLE (s.machine.x 6+BitVec.ofNat 64 link) 8 = s.entry.machine.x 30)
    (hhost : ∀ j : Fin 10,
      s.machine.mem.readLE (s.machine.x 6+BitVec.ofNat 64 (8*j.val)) 8 =
        s.entry.machine.x ⟨19+j.val, by omega⟩) :
    ABIFrame s.entry.machine (Word.execute (rootExit results link) s).machine ∧
      (Word.execute (rootExit results link) s).machine.pc = s.entry.machine.x 30 := by
  have hp := Word.reserved_execute (rootExit results link) s (rootExit_reserved results link)
  refine ⟨abi_of_restored s _ hstack hreserved ⟨hp.1,hp.2.2.1,hp.2.2.2.1,hp.2.2.2.2⟩ ?_ ?_, ?_⟩
  · rw [Word.execute_machine]
    exact (rootExit_link s.machine results link).1.trans hlink
  · intro j
    rw [Word.execute_machine, rootExit_host]
    exact hhost j
  · rw [Word.execute_machine]
    exact (rootExit_link s.machine results link).2.trans hlink

theorem rootExit_observation (image : Image) (a : EntryInput) (s : FragmentV1Machine.State)
    (results : Fin 3 → Nat) (link : Nat) (values : Fin 3 → Addr) (o : Observation)
    (hv : ∀ j, s.machine.mem.readLE (s.machine.x 6+BitVec.ofNat 64 (results j)) 8 = values j)
    (ho : observeChecked a s.machine.mem s.initialized
      (values 0).toNat (values 1).toNat (values 2).toNat = some o) :
    image.machine.observation a (Word.execute (rootExit results link) s) = some o := by
  change observeChecked a (Word.execute (rootExit results link) s).machine.mem
    (Word.execute (rootExit results link) s).initialized
    ((Word.execute (rootExit results link) s).machine.x 0).toNat
    ((Word.execute (rootExit results link) s).machine.x 1).toNat
    ((Word.execute (rootExit results link) s).machine.x 2).toNat = some o
  rw [rootExit_initialized, Word.execute_machine, rootExit_mem]
  have h0 := (rootExit_result s.machine results link 0).trans (hv 0)
  have h1 := (rootExit_result s.machine results link 1).trans (hv 1)
  have h2 := (rootExit_result s.machine results link 2).trans (hv 2)
  change (Lower.execList (rootExit results link) s.machine).x 0 = values 0 at h0
  change (Lower.execList (rootExit results link) s.machine).x 1 = values 1 at h1
  change (Lower.execList (rootExit results link) s.machine).x 2 = values 2 at h2
  rw [h0, h1, h2]
  exact ho

/-- Whole encoded egress from a root body relation. The future return-expression
simulation supplies result-slot values, Located and Safe; placement derives all
fetch/immutable/ABI completion fields from those local obligations. -/
theorem rootExit_completion (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (results : Fin 3 → Nat)
    (values : Fin 3 → Addr) (o : Observation)
    (hp : ImagePlacement p image) (h : StateRel p image a ir s) (hcall : ir.callers = [])
    (hv : ∀ j, s.machine.mem.readLE (s.machine.x 6+BitVec.ofNat 64 (results j)) 8 = values j)
    (ho : observeChecked a s.machine.mem s.initialized
      (values 0).toNat (values 1).toNat (values 2).toNat = some o)
    (hlocated : ∀ layout ∈ image.allocation.frames, layout.function = ir.frame.function →
      Word.Located image (rootExit results (layout.offset+layout.savedLink)) s)
    (hsafe : ∀ layout ∈ image.allocation.frames, layout.function = ir.frame.function →
      Word.Safe (rootExit results (layout.offset+layout.savedLink)) s) :
    MachineCompletion image a s o := by
  have hsaved : SavedLinkRel p image a s [ir.frame] [] := by simpa [hcall] using h.savedLinks
  obtain ⟨_, layout, hl, hf, _, hlink⟩ := hsaved
  have hx := rootExit_abi s results (layout.offset+layout.savedLink) h.stack h.reserved
    (by simpa only [h.frameBase] using hlink)
    (fun j => by simpa only [h.frameBase] using (h.savedHost j.val j.isLt).2)
  exact Word.completion_of_located p image a ir s _ o hp h (hlocated layout hl hf)
    (hsafe layout hl hf) hx.2 (rootExit_observation image a s results _ values o hv ho) hx.1

#print axioms rootExit_result
#print axioms rootExit_abi
#print axioms rootExit_completion
end Recipe
end Validator.Lower.FragmentV1
