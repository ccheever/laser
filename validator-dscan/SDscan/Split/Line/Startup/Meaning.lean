import SDscan.Split.Line.Startup.Data
import SDscan.Split.Line.RootModel

-- @ref LLP 0002.003#34-producers — interpret the startup scratch certificate over real register and memory words.
namespace SDscan.Split.Line.Startup
open Validator Arm64 Showcase.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def environment (a : EntryInput) : EntryInput := {a with n := 0,source := a.scratch,frames := a.scratch+8}
def value (a : EntryInput) (s : Arm64.State) (slot : Nat) : Addr :=
  if h : slot < 31 then s.x ⟨slot,h⟩ else if slot = 31 then s.mem.readLE (a.frames+19664) 8
  else s.mem.readLE (a.frames+19720) 8

def Holds (a : EntryInput) (row : RootRow) (s : Arm64.State) : Prop :=
  ∀ slot, slot < 33 → RootKnown (environment a) (rootAt row slot) (value a s slot)

def sourceValue (a : EntryInput) (s : Arm64.State) (ref : Nat) : Addr :=
  if ref = 34 then a.scratch+8 else if ref = 33 then 0 else value a s ref

theorem zero_known (a : EntryInput) : RootKnown (environment a) 8 0 := root_zero_constant _
theorem next_known (a : EntryInput) : RootKnown (environment a) 4 (a.scratch+8) := by
  intro tag bit
  have only : ∀ t : Fin 4, (4#4).getLsbD t.val = true → t.val = 2 := by decide +kernel
  have same := only tag bit
  simp only [rootConstant,same,environment]

theorem source_known (a : EntryInput) (r : RootRow) (s : Arm64.State) (held : Holds a r s)
    (ref : Nat) (bound : ref ≤ 34) : RootKnown (environment a) (sourceMask r ref) (sourceValue a s ref) := by
  by_cases last : ref = 34
  · simp only [sourceMask,sourceValue,last,↓reduceIte]
    exact next_known a
  · by_cases zero : ref = 33
    · simp only [sourceMask,sourceValue,rootSourceMask,last,zero,↓reduceIte]
      exact zero_known a
    · simp only [sourceMask,sourceValue,rootSourceMask,last,zero,↓reduceIte]
      exact held ref (by omega)

theorem read_value (a : EntryInput) (s : Arm64.State) (r : Reg) :
    sourceValue a s (rootRegisterRef r) = s.readX r := by
  by_cases physical : r.toNat < 31
  · have last : r.toNat ≠ 34 := by omega
    have zero : r.toNat ≠ 33 := by omega
    simp only [sourceValue,rootRegisterRef,value,physical,last,zero,↓reduceIte,↓reduceDIte,State.readX]
  · simp +decide only [sourceValue,rootRegisterRef,physical,↓reduceIte,State.readX,↓reduceDIte,Bool.false_eq_true]

theorem read_known (a : EntryInput) (row : RootRow) (s : Arm64.State) (held : Holds a row s) (r : Reg) :
    RootKnown (environment a) (rootRead row r) (s.readX r) := by
  have known := source_known a row s held (rootRegisterRef r) (by have := root_ref_bound r; omega)
  rw [read_value] at known
  have ref : rootRegisterRef r ≠ 34 := by have := root_ref_bound r; omega
  simpa only [sourceMask,ref,↓reduceIte,root_register_mask] using known

theorem read_zero (a : EntryInput) (row : RootRow) (s : Arm64.State) (held : Holds a row s)
    (r : Reg) (bit : (rootRead row r).getLsbD 3 = true) : s.readX r = 0 := (read_known a row s held r) 3 bit

theorem read_scratch (a : EntryInput) (row : RootRow) (s : Arm64.State) (held : Holds a row s)
    (r : Reg) (bit : (rootRead row r).getLsbD 1 = true) : s.readX r = a.scratch :=
  (read_known a row s held r) 1 bit

#print axioms read_zero
#print axioms read_scratch
end SDscan.Split.Line.Startup
