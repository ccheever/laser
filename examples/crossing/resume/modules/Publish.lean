-- @ref LLP 0049.017.010.001#what-survives-a-retry
import Std
namespace Publish

-- Logical allocation identity and word offsets. Permission to read
-- must come back from the edit before any observation.
structure View where
  owner : Nat
  start : Nat
  size : Nat
  deriving DecidableEq

abbrev Heap := Nat → Nat → Nat
structure Return where
  site : Nat
  dst : View
  status : Nat
  count : Nat
  written : Nat
  post : Heap

def contents (h : Heap) (v : View) (i : Nat) := h v.owner (v.start+i)
def outside (v : View) (id p : Nat) := id ≠ v.owner ∨ p < v.start ∨ v.start+v.size ≤ p

-- The provider promises publication on success only. A partial
-- failure can leave different contents and zero committed elements.
structure Law (before : Heap) (r : Return) (pcs : List Nat) : Prop where
  fits : r.written ≤ r.dst.size
  writes : r.written = pcs.length
  status : r.count = if r.status = 0 then r.written else 0
  writtenAt : ∀ i x, pcs[i]? = some x → contents r.post r.dst i = x
  frame : ∀ id p, outside {r.dst with size := r.written} id p → r.post id p = before id p

-- A source observation identifies the producing invocation. A new
-- load additionally needs the caller's current read permission.
def MayRead (r : Return) (site : Nat) (v : View) (i : Nat) :=
  site = r.site ∧ v = r.dst ∧ r.status = 0 ∧ i < r.count
def shortened (r : Return) : Option View :=
  if r.status = 0 then some {r.dst with size := r.count} else none

theorem authorized {h r xs} (law : Law h r xs) {site v i} (read : MayRead r site v i) :
    i < v.size ∧ ∃ x, xs[i]? = some x ∧ contents r.post v i = x := by
  obtain ⟨_,rfl,ok,valid⟩ := read
  rw [law.status,ite_eq_left ok] at valid
  have index := valid
  rw [law.writes] at index
  have get : xs[i]? = some xs[i] := List.getElem?_eq_getElem index
  exact ⟨Nat.lt_of_lt_of_le valid law.fits,_,get,law.writtenAt i _ get⟩

theorem disjoint {h r xs} (law : Law h r xs) (v : View)
    (sep : v.owner ≠ r.dst.owner ∨ v.start+v.size ≤ r.dst.start ∨
      r.dst.start+r.dst.size ≤ v.start) (i : Nat) (valid : i < v.size) :
    contents r.post v i = contents h v i := by
  apply law.frame
  have := law.fits
  simp only [outside]
  omega

theorem retry {h r xs next ys} (first : Law h r xs) (second : Law r.post next ys)
    (succeeded : r.status = 0) (fail : next.status ≠ 0) (pos : 0 < r.count) :
    (∃ x, xs[r.count-1]? = some x ∧ contents r.post r.dst (r.count-1) = x) ∧
    next.count = 0 ∧ shortened next = none ∧
    ∀ site v i, ¬ MayRead next site v i := by
  refine ⟨(authorized first (site:=r.site) (v:=r.dst) (i:=r.count-1)
    ⟨rfl,rfl,succeeded,by omega⟩).2,by rw [second.status,ite_eq_right fail],
    by simp [shortened,fail],fun _ _ _ bad => fail bad.2.2.1⟩

-- The grant is a parameter supplied by the lexical edit discipline.
-- Neither the history nor equality of memory can manufacture it.
structure Current where
  latest : Return
  readable : View → Prop

def Reads (now : Current) (claim : Return) (i : Nat) :=
  now.readable claim.dst ∧ now.latest = claim ∧
    MayRead claim now.latest.site now.latest.dst i

theorem currentRead {h r xs now i} (law : Law h r xs) (read : Reads now r i) :
    i < now.latest.dst.size ∧
    ∃ x, xs[i]? = some x ∧ contents now.latest.post now.latest.dst i = x := by
  obtain ⟨_,eq,ok⟩ := read
  rw [eq] at ok ⊢
  exact authorized law ok

theorem republished {h r xs next ys} (first : Law h r xs) (second : Law r.post next ys)
    (same : r.dst = next.dst) (different : r.site ≠ next.site) (partialWrite : 0 < next.written)
    (ok : r.status = 0) (fail : next.status ≠ 0) (pos : 0 < r.count)
    (grant : View → Prop) :
    let now : Current := ⟨next,grant⟩
    (∃ x, xs[r.count-1]? = some x ∧ contents r.post r.dst (r.count-1) = x) ∧
    (∃ x, ys[0]? = some x ∧ contents now.latest.post r.dst 0 = x) ∧
    ∀ i, ¬ Reads now r i ∧ ¬ Reads now next i := by
  obtain ⟨past,_,_,refuse⟩ := retry first second ok fail pos
  rw [second.writes] at partialWrite
  have get := List.getElem?_eq_getElem partialWrite
  exact ⟨past,⟨_,get,by rw [same]; exact second.writtenAt 0 _ get⟩,fun i =>
    ⟨fun stale => different (congrArg Return.site stale.2.1.symm),fun bad => refuse _ _ i bad.2.2⟩⟩

#print axioms currentRead
#print axioms republished

-- Same returned storage and equal contents alone cannot authorize
-- this call's read. Compare the historical scalar with a fresh load.
def cells (n : Nat) : Heap := fun id i => if id ≠ 7 then 99 else if i = 0 then 0 else if i = 1 then n else 99
def prior : Return := ⟨1,⟨7,0,2⟩,0,2,2,cells 2⟩
def failed (n : Nat) : Return := ⟨2,prior.dst,2,0,2,cells n⟩
theorem inhabited (n : Nat) :
    Law (fun _ _ => 99) prior [0,2] ∧ Law prior.post (failed n) [0,n] := by
  constructor <;> refine ⟨Nat.le_refl _,rfl,rfl,?_,?_⟩
  · intro i x h
    match i with
    | 0 | 1 | _+2 => simp [contents,prior,cells] at h ⊢ <;> exact h
  · intro id p h
    by_cases same : id = 7
    · simp [outside,prior,same] at h
      simp [prior,cells,same,show p ≠ 0 by omega,show p ≠ 1 by omega]
    · simp [prior,cells,same]
  · intro i x h
    match i with
    | 0 | 1 | _+2 => simp [contents,prior,failed,cells] at h ⊢ <;> exact h
  · intro id p h
    by_cases same : id = 7
    · simp [outside,prior,failed,same] at h
      simp [prior,failed,cells,same,show p ≠ 0 by omega,show p ≠ 1 by omega]
    · simp [prior,failed,cells,same]

#print axioms inhabited
theorem stale : Reads ⟨prior, fun _ => True⟩ prior 1 ∧
    ¬ Reads ⟨prior, fun _ => False⟩ prior 1 ∧
    ¬ Reads ⟨failed 1, fun _ => True⟩ prior 1 ∧
    ¬ Reads ⟨failed 2, fun _ => True⟩ prior 1 ∧
    contents prior.post prior.dst 1 = 2 ∧
    contents (failed 1).post prior.dst 1 = 1 ∧
    contents (failed 2).post prior.dst 1 = 2 ∧
    ¬ MayRead (failed 2) 2 prior.dst 1 ∧ ¬ MayRead prior 2 prior.dst 1 ∧
    ¬ MayRead prior 1 ⟨8,0,2⟩ 1 := by
  have bad (n : Nat) : failed n ≠ prior := by
    intro eq
    have h := congrArg Return.site eq
    exact (by decide : 2 ≠ 1) h
  refine ⟨⟨trivial,rfl,rfl,rfl,rfl,by decide⟩,fun h => h.1,fun h => bad 1 h.2.1,
    fun h => bad 2 h.2.1,?_⟩
  simp [contents,MayRead,failed,prior,cells]

-- Remaining space is checked before the u32 addition in advancing_last.
-- Positive widths keep the walk moving, including the last step.
theorem advance {pc n len : Nat} (fits : len < 2^32) (more : pc < len)
    (width : 0 < n) (space : n ≤ len-pc) :
    pc < pc+n ∧ pc+n ≤ len ∧ (pc+n) % 2^32 = pc+n :=
  ⟨by omega, by omega, Nat.mod_eq_of_lt (by omega)⟩

#print axioms advance
#print axioms authorized
#print axioms disjoint
#print axioms retry
#print axioms stale
end Publish
