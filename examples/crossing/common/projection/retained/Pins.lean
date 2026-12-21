-- @ref LLP 0049.017.014#chunk-contracts
import Trace

-- Refine Ultra's count of references with the identities of acquisitions
-- made by this issuer. Other outstanding references may predate the run.
namespace Pins
open LaserP.Settlement
set_option maxHeartbeats 1400000

structure Table where
  heap : Owned.Store
  retiredIds : List Nat
  last : Nat
  names : Nat → List Nat

def Valid (t : Table) :=
  ∀ i, (t.names i).length ≤ t.heap.held i ∧
    ∀ n ∈ t.names i, 0 < n ∧ n ≤ t.last ∧ t.last < 2^64

def beginAt (h : Owned.Store) (seed : Nat) : Table := ⟨h,[],seed,fun _ => []⟩

def pin (t : Table) (i : Nat) : Table :=
  ⟨Owners.acquire t.heap,t.retiredIds,t.last+1,fun j =>
    if i = j then (t.last+1) :: t.names j else t.names j⟩

def drop (t : Table) (i n : Nat) : Table :=
  ⟨Owners.release t.heap i,n :: t.retiredIds,t.last,fun j =>
    if i = j then (t.names j).filter (· != n) else t.names j⟩

def swap (t : Table) (v : Snapshot) := {t with heap := Owners.install t.heap v}
def close (t : Table) := {t with heap := Owners.close t.heap}

-- An allocation ID names a lifetime, not an address. Only a fresh
-- acquisition adds a name. Copying a number grants no extra reference.
inductive Path (start : Table) : List (Owners.Action Snapshot) → Table → Prop where
  | nil : Path start [] start
  | openPin {xs t i} : Path start xs t → t.heap.root = some i → t.last+1 < 2^64 →
      Path start (xs ++ [.acquire]) (pin t i)
  | release {xs t i n} : Path start xs t → n ∈ t.names i →
      Path start (xs ++ [.release i]) (drop t i n)
  | replace {xs t} : Path start xs t → (v : Snapshot) →
      Path start (xs ++ [.reserve,.publish t.heap.next v]) (swap t v)
  | shutdown {xs t} : Path start xs t →
      Path start (xs ++ [.close]) (close t)

variable {a t : Table} {xs : List (Owners.Action Snapshot)}

theorem pathHeap (p : Path a xs t) : t.heap = Owners.run a.heap xs := by
  induction p with
  | nil => rfl
  | openPin _ _ _ ih => simp only [pin,ih,Owners.run,List.foldl_append]; rfl
  | release _ _ ih => simp only [drop,ih,Owners.run,List.foldl_append]; rfl
  | replace _ _ ih => simp only [swap,ih,Owners.run,List.foldl_append]; rfl
  | shutdown _ ih => simp only [close,ih,Owners.run,List.foldl_append]; rfl

-- Express only the count equations of the imported public operations.
theorem acquired (h : Owned.Store) {i : Nat} (root : h.root = some i) (j : Nat) :
    (Owners.acquire h).held j = if i = j then h.held i+1 else h.held j := by
  simp only [Owners.acquire,root]
  rfl

theorem released (h : Owned.Store) {i : Nat} (nz : h.held i ≠ 0) (j : Nat) :
    (Owners.release h i).held j = if i = j then h.held i-1 else h.held j := by
  simp only [Owners.release,nz,ite_false]
  split <;> rfl

theorem closeHeld (h : Owned.Store) (i : Nat) : (Owners.close h).held i = h.held i := by
  unfold Owners.close
  split
  · rfl
  next j _ =>
    let temp := {h with root := none, held := fun k => if j = k then h.held j+1 else h.held k}
    change (Owners.release temp j).held i = h.held i
    rw [released temp (by simp [temp])]
    simp [temp]
    split <;> simp_all

theorem installed (h : Owned.Store) (v : Snapshot) (i : Nat) :
    (Owners.install h v).held i = h.held i := by
  have yes : (Owners.reserve h).pending h.next = true := by
    change (if h.next = h.next then true else h.pending h.next) = true
    simp
  rw [Owners.install,Owners.publish,ite_eq_left yes]
  exact closeHeld (Owners.reserve h) i

theorem removes {n : Nat} {xs : List Nat} (has : n ∈ xs) :
    (xs.filter (· != n)).length < xs.length := by
  induction xs with
  | nil => contradiction
  | cons x xs ih =>
    by_cases e : x = n
    · simp [e]
      exact Nat.lt_succ_of_le (List.length_filter_le _ _)
    have rest : n ∈ xs := (List.mem_cons.mp has).resolve_left (Ne.symm e)
    simp [e,ih rest]

theorem pinValid (v : Valid t) {i} (root : t.heap.root = some i)
    (room : t.last+1 < 2^64) : Valid (pin t i) := by
  intro j
  obtain ⟨count,old⟩ := v j
  by_cases e : i = j
  · subst j
    simp only [pin,acquired _ root,ite_true,List.length_cons,List.mem_cons]
    refine ⟨by omega,?_⟩
    rintro n (rfl|mem)
    · exact ⟨by omega,by omega,room⟩
    have := old n mem
    omega
  simpa [pin,acquired _ root,e] using
    (show (t.names j).length ≤ t.heap.held j ∧
       ∀ n ∈ t.names j, 0 < n ∧ n ≤ t.last+1 ∧ t.last+1 < 2^64 from
      ⟨count,fun n mem => by have := old n mem; omega⟩)

theorem dropValid (v : Valid t) {i n} (has : n ∈ t.names i) : Valid (drop t i n) := by
  intro j
  obtain ⟨count,old⟩ := v j
  have less := removes has
  have held := (v i).1
  have nz : t.heap.held i ≠ 0 := by omega
  by_cases e : i = j
  · subst j
    refine ⟨?_,?_⟩
    · simp only [drop,released _ nz,ite_true]
      omega
    simp only [drop,ite_true,List.mem_filter]
    exact fun n mem => old n mem.1
  simpa [drop,released _ nz,e] using v j

theorem safe (p : Path a xs t) (v : Valid a) : Valid t := by
  induction p with
  | nil => exact v
  | openPin _ root room ih => exact pinValid ih root room
  | release _ h ih => exact dropValid ih h
  | replace _ _ ih =>
    intro i
    simp only [swap,installed]
    exact ih i
  | shutdown _ ih =>
    intro i
    simp only [close,closeHeld]
    exact ih i

-- Once a name has disappeared it cannot reappear at that allocation.
-- This includes release through a copy of a previously issued name.
def Absent (t : Table) (i n : Nat) := n ≤ t.last ∧ n ∉ t.names i

theorem permanent {i n} (p : Path a xs t) (h : Absent a i n) : Absent t i n := by
  induction p with
  | nil => exact h
  | openPin _ _ _ ih =>
    obtain ⟨le,gone⟩ := ih
    unfold Absent pin
    simp only
    refine ⟨by omega,?_⟩
    split <;> simp [gone] <;> omega
  | release _ _ ih =>
    obtain ⟨le,gone⟩ := ih
    refine ⟨le,?_⟩
    simp only [drop]
    split <;> simp [gone]
  | replace _ _ ih => exact ih
  | shutdown _ ih => exact ih

theorem retired {i n} (v : Valid a) (active : n ∈ a.names i)
    (p : Path (drop a i n) xs t) : n ∉ t.names i := by
  have bound := (v i).2 n active
  exact (permanent p (i := i) (n := n) ⟨bound.2.1,by simp [drop]⟩).2

def Unique (t : Table) := ∀ i j n, n ∈ t.names i → n ∈ t.names j → i = j

theorem fresh {i} (v : Valid t) (u : Unique t) : Unique (pin t i) := by
  intro j k n l r
  by_cases eq : n = t.last+1
  · have onlyHere (m) (live : n ∈ (pin t i).names m) : i = m := by
      apply Classical.byContradiction
      intro ne
      have old : n ∈ t.names m := by simpa [pin,ne] using live
      have := (v m).2 _ old
      omega
    exact (onlyHere j l).symm.trans (onlyHere k r)
  have was (m) (live : n ∈ (pin t i).names m) : n ∈ t.names m := by
    simp only [pin] at live
    split at live <;> simpa [eq] using live
  exact u j k n (was j l) (was k r)

theorem unique (p : Path a xs t) (v : Valid a) (u : Unique a) : Unique t := by
  induction p with
  | nil => exact u
  | openPin pre _ _ ih => exact fresh (safe pre v) ih
  | @release _ s i n _ _ ih =>
    have was (m r : Nat) (live : r ∈ (drop s i n).names m) : r ∈ s.names m := by
      simp only [drop] at live
      split at live
      · exact (List.mem_filter.mp live).1
      exact live
    exact fun j k r l h => ih j k r (was j r l) (was k r h)
  | replace _ _ ih => exact ih
  | shutdown _ ih => exact ih

def start (h : Owned.Store) (seed i : Nat) := pin (beginAt h seed) i

theorem validStart {h : Owned.Store} {seed i : Nat} (root : h.root = some i)
    (room : seed+1 < 2^64) : Valid (start h seed i) :=
  pinValid (t := beginAt h seed) (by simp [Valid,beginAt]) root room

theorem uniqueStart {h : Owned.Store} {seed i : Nat} : Unique (start h seed i) :=
  fresh (t := beginAt h seed) (by simp [Valid,beginAt]) (by simp [Unique,beginAt])

theorem oldGone {i n} (v : Valid a) (u : Unique a) (active : n ∈ a.names i)
    (p : Path (drop a i n) xs t) (j : Nat) : n ∉ t.names j := by
  by_cases eq : i = j
  · subst j; exact retired v active p
  have no : n ∉ a.names j := fun mem => eq (u i j n active mem)
  exact (permanent p (i := j) (n := n)
    ⟨((v i).2 n active).2.1,by simpa [drop,eq] using no⟩).2

def Simple (t : Table) := ∀ i, (t.names i).Nodup

theorem simpleStart {h : Owned.Store} {seed i : Nat} : Simple (start h seed i) := by
  intro j
  by_cases e : i = j <;> simp [start,pin,beginAt,e]

theorem simple (p : Path a xs t) (v : Valid a) (u : Simple a) : Simple t := by
  induction p with
  | nil => exact u
  | @openPin _ s i pre _ _ ih =>
    intro j
    have new : s.last+1 ∉ s.names j := by
      intro mem
      have := ((safe pre v) j).2 _ mem
      omega
    by_cases e : i = j <;> simp [pin,e,new,ih j]
  | @release _ s i n _ _ ih =>
    intro j
    simp only [drop]
    split
    · rw [← (ih j).erase_eq_filter n]
      exact List.Nodup.erase n (ih j)
    exact ih j
  | replace _ _ ih => exact ih
  | shutdown _ ih => exact ih

theorem exactDrop {i n} (u : Simple t) (mem : n ∈ t.names i) :
    ((drop t i n).names i).length + 1 = (t.names i).length := by
  simp only [drop,ite_true,← (u i).erase_eq_filter n,List.length_erase_of_mem mem]
  have := List.length_pos_of_mem mem
  omega

-- Keep the name in the trace until the caller has proved continuity.
-- Project to the counted Ultra history only for the lifetime theorem.
theorem remains {i n} (p : Path a xs t) (live : n ∈ a.names i)
    (held : n ∉ t.retiredIds) : n ∈ t.names i := by
  induction p with
  | nil => exact live
  | openPin _ _ _ ih =>
    have mem := ih held
    simp only [pin]
    split <;> simp [mem]
  | release _ _ ih =>
    simp [drop] at held
    have mem := ih held.2
    simp only [drop]
    split <;> simp [mem,held.1]
  | replace _ _ ih => exact ih held
  | shutdown _ ih => exact ih held

theorem join {b : Table} {ys} (p : Path a xs b) (q : Path b ys t) :
    Path a (xs ++ ys) t := by
  induction q with
  | nil => simpa using p
  | openPin _ root room ih => rw [← List.append_assoc]; exact .openPin ih root room
  | release _ live ih => rw [← List.append_assoc]; exact .release ih live
  | replace _ v ih => rw [← List.append_assoc]; exact .replace ih v
  | shutdown _ ih => rw [← List.append_assoc]; exact .shutdown ih

end Pins
