import Validator.Lower.FragmentV1.Egress
import Validator.Lower.FragmentV1.CompactMemory

/-!
[inferred] Raw ingress's complete store-only prefix captures x0–x6, incoming
LR, and all host callee saves before scratch use. The caller supplies no
initialized frame byte. Descriptor derivation and the IR-frame construction
remain necessary for the full artifact-to-StateRel prologue.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — ingress begins at the actual raw ABI state.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Recipe
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 200000
attribute [-simp] Lower.exec_memory

def rawSaveSlots (arguments : Fin 7 → Nat) (link : Nat) : List RegisterSlot :=
  captureSlots arguments ++ [(30,link)] ++ hostSlots

def rawSave (arguments : Fin 7 → Nat) (link : Nat) : List Arm64.Instr :=
  saveSlots (rawSaveSlots arguments link)

attribute [local irreducible] Word.execute Lower.execList saveSlots rawSaveSlots

def entryArgument (a : EntryInput) (j : Fin 7) : Addr :=
  if j = 0 then a.source else if j = 1 then BitVec.ofNat 64 a.n
  else if j = 2 then a.tokens else if j = 3 then BitVec.ofNat 64 a.tokenCapacity
  else if j = 4 then a.refusals else if j = 5 then a.scratch else a.frames

theorem entry_arguments (p : Program) (a : EntryInput) (raw : Arm64.State)
    (h : MachineEntry p (·.machine.mem) (·.initialized) (·.machine.x)
      a raw.mem (lift p a raw)) :
    ∀ j : Fin 7, raw.x ⟨j.val, by omega⟩ = entryArgument a j := by
  obtain ⟨_, _, h0, h1, h2, h3, h4, h5, h6⟩ := h
  intro j
  have hj : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 ∨ j = 6 := by omega
  rcases hj with rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact h0
  · exact h1
  · exact h2
  · exact h3
  · exact h4
  · exact h5
  · exact h6

theorem rawSave_arg (arguments : Fin 7 → Nat) (link : Nat) (j : Fin 7) :
    (⟨j.val, by omega⟩, arguments j) ∈ rawSaveSlots arguments link := by
  unfold rawSaveSlots
  apply List.mem_append_left
  apply List.mem_append_left
  exact List.mem_map.mpr ⟨j, List.mem_finRange j, rfl⟩

theorem rawSave_host (arguments : Fin 7 → Nat) (link : Nat) (j : Fin 10) :
    (⟨19+j.val, by omega⟩, 8*j.val) ∈ rawSaveSlots arguments link := by
  unfold rawSaveSlots
  apply List.mem_append_right
  exact List.mem_map.mpr ⟨j, List.mem_finRange j, rfl⟩

theorem slotsDisjoint_of_offsets (base : Addr) (slots : List RegisterSlot) (extent : Nat)
    (hn : base.toNat+extent ≤ 2^64)
    (hb : ∀ slot ∈ slots, slot.2+8 ≤ extent)
    (hd : slots.Pairwise (fun x y => x.2+8 ≤ y.2 ∨ y.2+8 ≤ x.2)) :
    SlotsDisjoint base slots := by
  apply hd.imp_of_mem
  intro x y hx hy hsep i hi j hj he
  have hxbound := hb x hx
  have hybound := hb y hy
  have hxval : (base+BitVec.ofNat 64 x.2+BitVec.ofNat 64 i).toNat = base.toNat+(x.2+i) := by
    rw [BitVec.add_assoc, ← BitVec.ofNat_add, Lower.add_toNat _ _ (by omega)]
  have hyval : (base+BitVec.ofNat 64 y.2+BitVec.ofNat 64 j).toNat = base.toNat+(y.2+j) := by
    rw [BitVec.add_assoc, ← BitVec.ofNat_add, Lower.add_toNat _ _ (by omega)]
  have hv := congrArg BitVec.toNat he
  rw [hxval, hyval] at hv
  rcases hsep with hsep | hsep <;> omega

/-- Keeping the slot list abstract prevents elaboration from expanding all
18 nested sparse-memory updates while checking a generic capture theorem. -/
theorem saveSlots_capture_pair (slots : List RegisterSlot) (s : FragmentV1Machine.State)
    (base : Addr) (hb : s.machine.x 6 = base) (hd : SlotsDisjoint base slots)
    (slot : RegisterSlot) (hm : slot ∈ slots) :
    (Word.execute (saveSlots slots) s).machine.mem.readLE (base+BitVec.ofNat 64 slot.2) 8 =
      s.machine.x slot.1 ∧ SlotInitialized (Word.execute (saveSlots slots) s)
        (base+BitVec.ofNat 64 slot.2) := by
  constructor
  · rw [Word.execute_machine]
    exact saveSlots_value slots s.machine base hb hd slot hm
  · rw [← hb]
    exact saveSlots_initialized slots s slot hm

/-- All argument, link and host captures coexist after the final store. No
initialized private byte is a premise, and the original raw register is saved. -/
theorem rawSave_captures (p : Program) (a : EntryInput) (raw : Arm64.State)
    (arguments : Fin 7 → Nat) (link : Nat)
    (hd : SlotsDisjoint (raw.x 6) (rawSaveSlots arguments link)) :
    ∀ slot ∈ rawSaveSlots arguments link,
      (Word.execute (rawSave arguments link) (lift p a raw)).machine.mem.readLE
        (raw.x 6+BitVec.ofNat 64 slot.2) 8 = raw.x slot.1 ∧
      SlotInitialized (Word.execute (rawSave arguments link) (lift p a raw))
        (raw.x 6+BitVec.ofNat 64 slot.2) := by
  intro slot hm
  exact saveSlots_capture_pair (rawSaveSlots arguments link) (lift p a raw) (raw.x 6) rfl hd slot hm

theorem rawSave_encoded (p : Program) (a : EntryInput) (raw : Arm64.State)
    (arguments : Fin 7 → Nat) (link : Nat)
    (hd : Word.Decodes (rawSave arguments link) (lift p a raw)) :
    ∃ t, FragmentV1Machine.run 18 (lift p a raw) = some t ∧ t.entry.machine = raw := by
  refine ⟨Word.execute (rawSave arguments link) (lift p a raw), ?_, ?_⟩
  · have hlen : (rawSave arguments link).length = 18 := by
      simp [rawSave, saveSlots, rawSaveSlots, captureSlots, hostSlots]
    simpa only [hlen] using Word.run_of_decodes _ _ hd
  · rw [Word.execute_entry]
    rfl

/-- Initializing nonparameter homes writes full eight-byte zero slots. -/
def zeroHomes (offsets : List Nat) : List Arm64.Instr :=
  compactConstant 0 0 ++ saveSlots (offsets.map (fun off => (0,off)))

theorem zeroHomes_value (s : Arm64.State) (offsets : List Nat)
    (hd : SlotsDisjoint (s.x 6) (offsets.map (fun off => (0,off))))
    (off : Nat) (hm : off ∈ offsets) :
    (Lower.execList (zeroHomes offsets) s).mem.readLE (s.x 6+BitVec.ofNat 64 off) 8 = 0 := by
  have hr := saveSlots_value (offsets.map (fun off => (0,off)))
    (Lower.execList (compactConstant 0 0) s) (s.x 6)
    (compactConstant_other s 0 6 0 (by decide)) hd (0,off)
    (List.mem_map.mpr ⟨off,hm,rfl⟩)
  simpa only [zeroHomes, Lower.execList_append, compactConstant_value] using hr

#print axioms rawSave_captures
#print axioms rawSave_encoded
#print axioms zeroHomes_value
end Recipe
end Validator.Lower.FragmentV1
