import Validator.Lower.FragmentV1.HomeStores
import Validator.Lower.FragmentV1.Completion

/-!
[inferred] Word-level LR and spill facts apply to any callee preserving its
caller's disjoint slots. The call-graph/recipe certificate is still required
to derive that preservation from a particular compiler.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — spill-all calls use one saved incoming link per static frame.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
open FragmentV1Machine
namespace Recipe
set_option backward.isDefEq.respectTransparency false

theorem bl_correct (s : Arm64.State) (off : Addr) :
    Arm64.exec (.branch true off) s = {s.writeX 30 (s.pc+4) with pc := s.pc+off} := rfl

theorem ret_correct (s : Arm64.State) :
    Arm64.exec (.branchReg 30 true) s = {s with pc := s.x 30} := rfl

theorem bl_preserves_mem (s : FragmentV1Machine.State) (off : Addr) :
    (Word.exec (.branch true off) s).machine.mem = s.machine.mem ∧
      (Word.exec (.branch true off) s).initialized = s.initialized := by
  constructor
  · rfl
  · funext addr; simp [Word.exec, written, Arm64.Conformance.stores]

def saveLink (layout : FunctionFrame) (scratch : Fin 31) : List Arm64.Instr :=
  memoryAt false .x 30 6 scratch (layout.offset+layout.savedLink)

def restoreLink (layout : FunctionFrame) (scratch : Fin 31) : List Arm64.Instr :=
  memoryAt true .x 30 6 scratch (layout.offset+layout.savedLink)

theorem saveLink_value (layout : FunctionFrame) (scratch : Fin 31) (s : Arm64.State)
    (hb : (6 : Fin 31) ≠ scratch) (hl : (30 : Fin 31) ≠ scratch) :
    (Lower.execList (saveLink layout scratch) s).mem.readLE
      (s.x 6+BitVec.ofNat 64 (layout.offset+layout.savedLink)) 8 = s.x 30 := by
  rw [saveLink, memoryAt_store s .x 30 6 scratch _ (by decide) hb hl]
  exact readLE_writeLE s.mem _ 8 (s.x 30) (by decide)

theorem restoreLink_value (layout : FunctionFrame) (scratch : Fin 31) (s : Arm64.State)
    (hb : (6 : Fin 31) ≠ scratch) :
    (Lower.execList (restoreLink layout scratch) s).x 30 =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 (layout.offset+layout.savedLink)) 8 := by
  simp [restoreLink, memoryAt_load, hb, Arm64.Size.bytes]

/-- A nested BL changes live x30 but never the function's saved incoming link. -/
theorem savedLink_survives_bl (layout : FunctionFrame) (scratch : Fin 31)
    (s : Arm64.State) (off : Addr) (hb : (6 : Fin 31) ≠ scratch)
    (hl : (30 : Fin 31) ≠ scratch) :
    (Arm64.exec (.branch true off) (Lower.execList (saveLink layout scratch) s)).mem.readLE
      (s.x 6+BitVec.ofNat 64 (layout.offset+layout.savedLink)) 8 = s.x 30 := by
  rw [bl_correct]
  exact saveLink_value layout scratch s hb hl

/-- Post-callee restoration uses the saved incoming link, not the latest BL's fallthrough. -/
theorem restore_return (layout : FunctionFrame) (scratch : Fin 31)
    (s : Arm64.State) (incoming : Addr) (hb : (6 : Fin 31) ≠ scratch)
    (hslot : s.mem.readLE (s.x 6+BitVec.ofNat 64 (layout.offset+layout.savedLink)) 8 = incoming) :
    (Lower.execList (restoreLink layout scratch ++ [.branchReg 30 true]) s).pc = incoming ∧
      (Lower.execList (restoreLink layout scratch ++ [.branchReg 30 true]) s).x 30 = incoming := by
  simp [Arm64.State.readX, restoreLink_value, hb, hslot]

def spill (home : Home) (layout : FunctionFrame) (r scratch : Fin 31) : List Arm64.Instr :=
  memoryAt false .x r 6 scratch (layout.offset+home.offset)

def reload (home : Home) (layout : FunctionFrame) (r scratch : Fin 31) : List Arm64.Instr :=
  memoryAt true .x r 6 scratch (layout.offset+home.offset)

/-- Even a source-undefined local has machine bits that can be spilled safely;
no read of the previously uninitialized canonical home occurs. -/
theorem spill_value (home : Home) (layout : FunctionFrame) (r scratch : Fin 31)
    (s : Arm64.State) (hb : (6 : Fin 31) ≠ scratch) (hr : r ≠ scratch) :
    (Lower.execList (spill home layout r scratch) s).mem.readLE
      (s.x 6+BitVec.ofNat 64 (layout.offset+home.offset)) 8 = s.x r := by
  rw [spill, memoryAt_store s .x r 6 scratch _ (by decide) hb hr]
  exact readLE_writeLE s.mem _ 8 (s.x r) (by decide)

theorem reload_value (home : Home) (layout : FunctionFrame) (r scratch : Fin 31)
    (s : Arm64.State) (hb : (6 : Fin 31) ≠ scratch) :
    (Lower.execList (reload home layout r scratch) s).x r =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 (layout.offset+home.offset)) 8 := by
  simp [reload, memoryAt_load, hb, Arm64.Size.bytes]

end Recipe

/-- Save/restore plus the no-write discipline gives the complete external ABI,
including full vectors. Restoration facts are per slot, not liveness claims. -/
theorem abi_of_restored (s t : FragmentV1Machine.State)
    (hs : s.machine.sp = s.entry.machine.sp)
    (hr : s.machine.x 18 = s.entry.machine.x 18 ∧ s.machine.x 29 = s.entry.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → s.machine.v r = s.entry.machine.v r)
    (hpres : t.machine.sp = s.machine.sp ∧ t.machine.x 18 = s.machine.x 18 ∧
      t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r)
    (hl : t.machine.x 30 = s.entry.machine.x 30)
    (hh : ∀ j : Fin 10, t.machine.x ⟨19+j.val, by omega⟩ =
      s.entry.machine.x ⟨19+j.val, by omega⟩) :
    ABIFrame s.entry.machine t.machine := by
  refine ⟨hpres.1.trans hs, hl, hpres.2.1.trans hr.1, ?_,
    fun r h1 h2 => (hpres.2.2.2 r h1 h2).trans (hr.2.2 r h1 h2)⟩
  intro r h1 h2
  by_cases he : r.val = 29
  · have hreg : r = 29 := Fin.ext he
    subst r
    exact hpres.2.2.1.trans hr.2.1
  · have hreg : r = ⟨19+(r.val-19), by omega⟩ := by
      apply Fin.ext
      change r.val = 19+(r.val-19)
      omega
    simpa only [← hreg] using hh ⟨r.val-19, by omega⟩

#print axioms Recipe.restore_return
#print axioms Recipe.spill_value
#print axioms abi_of_restored
end Validator.Lower.FragmentV1
