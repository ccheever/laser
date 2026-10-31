import SDscan.Split.Line.RootData
import SDscan.Split.Line.Source

/-! [inferred] Semantics of the proposed exact-value certificate. These
definitions do not assume that the certificate holds of actual prefixes.
-- @ref LLP 0002.003#34-producers — expose the value and home-protection obligations of finite propagation.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def rootConstant (a : EntryInput) (tag : Fin 4) : Addr :=
  match tag.val with
  | 0 => BitVec.ofNat 64 a.n
  | 1 => a.source
  | 2 => a.frames
  | _ => 0

def RootKnown (a : EntryInput) (mask : BitVec 4) (value : Addr) : Prop :=
  ∀ tag : Fin 4, mask.getLsbD tag.val = true → value = rootConstant a tag

def rootValue (a : EntryInput) (state : Arm64.State) (slot : Nat) : Addr :=
  if h : slot < 31 then state.x ⟨slot,h⟩
  else if slot = 31 then state.mem.readLE (a.frames+18944) 8
  else state.mem.readLE (a.frames+19616) 8

def RootHolds (a : EntryInput) (row : RootRow) (state : Arm64.State) : Prop :=
  ∀ slot, slot < 33 → RootKnown a (rootAt row slot) (rootValue a state slot)

theorem root_known_zero (a : EntryInput) (value : Addr) : RootKnown a 0 value := by
  intro tag bit
  simp at bit

theorem root_known_subset (a : EntryInput) (before after : BitVec 4) (value : Addr)
    (known : RootKnown a before value) (subset : after &&& before = after) :
    RootKnown a after value := by
  intro tag bit
  have both := congrArg (fun mask : BitVec 4 => mask.getLsbD tag.val) subset
  rw [BitVec.getLsbD_and,bit] at both
  exact known tag (by simpa using both)

theorem root_at_get (row : RootRow) (slot : Nat) : rootAt row slot = row[slot]! := by
  simp only [rootAt,Array.getElem!_eq_getD,Array.getD_eq_getD_getElem?]
  rfl

theorem root_at_set_same (row : RootRow) (size : row.size = 33) (slot : Nat)
    (inside : slot < 33) (mask : BitVec 4) : rootAt (row.set! slot mask) slot = mask := by
  rw [root_at_get]
  exact Array.getElem!_set!_self row slot mask (by omega)

theorem root_at_set_other (row : RootRow) (slot other : Nat) (different : slot ≠ other)
    (mask : BitVec 4) : rootAt (row.set! other mask) slot = rootAt row slot := by
  rw [root_at_get,root_at_get]
  exact Array.getElem!_set!_ne row other slot mask different.symm

theorem root_holds_set (a : EntryInput) (row : RootRow) (size : row.size = 33)
    (state : Arm64.State) (held : RootHolds a row state) (slot : Nat) (inside : slot < 33)
    (mask : BitVec 4) (known : RootKnown a mask (rootValue a state slot)) :
    RootHolds a (row.set! slot mask) state := by
  intro other bound
  by_cases equal : other = slot
  · subst other
    rw [root_at_set_same row size slot inside mask]
    exact known
  · rw [root_at_set_other row other slot equal mask]
    exact held other bound

theorem root_holds_weaken (a : EntryInput) (before after : RootRow) (state : Arm64.State)
    (held : RootHolds a before state)
    (subset : ∀ slot, slot < 33 → rootAt after slot &&& rootAt before slot = rootAt after slot) :
    RootHolds a after state := by
  intro slot bound
  exact root_known_subset a _ _ _ (held slot bound) (subset slot bound)

theorem root_initial_holds (run : Run 3) :
    RootHolds run.a rootInitial (Reference.state 3 run.a run.target).machine := by
  intro slot inside tag bit
  have x0 := run.machine.2.2.1
  have x1 := run.machine.2.2.2.1
  have x6 := run.machine.2.2.2.2.2.2.2.2
  change run.target.machine.x 0 = run.a.source at x0
  change run.target.machine.x 1 = BitVec.ofNat 64 run.a.n at x1
  change run.target.machine.x 6 = run.a.frames at x6
  have patterns : ∀ slot : Fin 33, ∀ tag : Fin 4,
      (rootAt rootInitial slot.val).getLsbD tag.val = true →
      (slot.val = 0 ∧ tag.val = 1) ∨ (slot.val = 1 ∧ tag.val = 0) ∨
      (slot.val = 6 ∧ tag.val = 2) := by decide +kernel
  rcases patterns ⟨slot,inside⟩ tag bit with ⟨atSlot,atTag⟩ | ⟨atSlot,atTag⟩ | ⟨atSlot,atTag⟩
  · change slot = 0 at atSlot
    subst slot
    simp only [rootValue,rootConstant,atTag,↓reduceDIte,show 0 < 31 by decide]
    change run.target.machine.x 0 = run.a.source
    exact x0
  · change slot = 1 at atSlot
    subst slot
    simp only [rootValue,rootConstant,atTag,↓reduceDIte,show 1 < 31 by decide]
    change run.target.machine.x 1 = BitVec.ofNat 64 run.a.n
    exact x1
  · change slot = 6 at atSlot
    subst slot
    simp only [rootValue,rootConstant,atTag,↓reduceDIte,show 6 < 31 by decide]
    change run.target.machine.x 6 = run.a.frames
    exact x6

#print axioms root_initial_holds
end SDscan.Split.Line
