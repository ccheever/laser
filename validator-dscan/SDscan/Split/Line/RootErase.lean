import SDscan.Split.Line.RootMeaning

/-! [inferred] Erasing written registers is a sound abstract frame rule.
The instruction-specific transfer must still justify new exact values and
protect the two root homes.
-- @ref LLP 0002.003#34-producers — isolate the generic finite-map proof from instruction and memory provenance.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def rootClear (row : RootRow) (key : Nat) : RootRow :=
  if key < 31 then row.set! key 0 else row

def rootErase (row : RootRow) (keys : List Nat) : RootRow := keys.foldl rootClear row

theorem root_clear_size (row : RootRow) (key : Nat) : (rootClear row key).size = row.size := by
  unfold rootClear
  split <;> simp only [Array.size_set!]

theorem root_erase_size (row : RootRow) (keys : List Nat) : (rootErase row keys).size = row.size := by
  induction keys generalizing row with
  | nil => rfl
  | cons first rest ih =>
    change (rootErase (rootClear row first) rest).size = row.size
    rw [ih,root_clear_size]

theorem root_clear_at (row : RootRow) (size : row.size = 33) (key slot : Nat) (inside : slot < 33) :
    rootAt (rootClear row key) slot = if slot < 31 ∧ slot = key then 0 else rootAt row slot := by
  by_cases valid : key < 31
  · simp only [rootClear,valid,↓reduceIte]
    by_cases equal : slot = key
    · subst key
      rw [root_at_set_same row size slot inside]
      simp only [valid,↓reduceIte,and_self]
    · rw [root_at_set_other row slot key equal]
      simp only [equal,and_false,↓reduceIte]
  · simp only [rootClear,valid,↓reduceIte]
    have absent : ¬(slot < 31 ∧ slot = key) := by omega
    simp only [absent,↓reduceIte]

theorem root_erase_at (row : RootRow) (size : row.size = 33) (keys : List Nat) (slot : Nat)
    (inside : slot < 33) : rootAt (rootErase row keys) slot =
      if slot < 31 ∧ slot ∈ keys then 0 else rootAt row slot := by
  induction keys generalizing row with
  | nil => simp only [rootErase,List.foldl_nil,List.not_mem_nil,and_false,↓reduceIte]
  | cons first rest ih =>
    change rootAt (rootErase (rootClear row first) rest) slot = _
    rw [ih _ ((root_clear_size row first).trans size),root_clear_at row size first slot inside]
    by_cases valid : slot < 31 <;> by_cases firstEq : slot = first <;> by_cases tail : slot ∈ rest <;>
      simp_all only [List.mem_cons,or_self,or_true,true_or,false_or,and_true,and_false,
        true_and,false_and,↓reduceIte]

def EffectsFrame (instruction : Instr) (state : Arm64.State) : Prop :=
  ∀ r : Fin 31, r.val ∉ (effects instruction).2 → (Arm64.exec instruction state).x r = state.x r

theorem root_erase_sound (a : EntryInput) (row : RootRow) (size : row.size = 33)
    (source target : Arm64.State) (held : RootHolds a row source) (keys : List Nat)
    (frame : ∀ r : Fin 31, r.val ∉ keys → target.x r = source.x r)
    (homes : ∀ slot, 31 ≤ slot → slot < 33 → rootValue a target slot = rootValue a source slot) :
    RootHolds a (rootErase row keys) target := by
  intro slot inside
  rw [root_erase_at row size keys slot inside]
  by_cases written : slot < 31 ∧ slot ∈ keys
  · simp only [written,↓reduceIte]
    exact root_known_zero a _
  · simp only [written,↓reduceIte]
    have same : rootValue a target slot = rootValue a source slot := by
      by_cases gp : slot < 31
      · simp only [rootValue,gp,↓reduceDIte]
        exact frame ⟨slot,gp⟩ (fun member => written ⟨gp,member⟩)
      · exact homes slot (by omega) inside
    rw [same]
    exact held slot inside

#print axioms root_erase_sound
end SDscan.Split.Line
