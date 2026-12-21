-- @ref LLP 0049.017.014#chunk-contracts
import GrantBytes

namespace IndexRead
open Route Octets
set_option maxRecDepth 16000
set_option maxHeartbeats 1600000

structure Code where
  base : Nat
  words : List Nat
  scratch : Bool
  fuel : State → Nat

def atPC (a : Code) (i k : Nat) (s : State) (v : View) :=
  Route.execute (a.words.zipIdx.map fun (w,i) => (a.base+4*i,w)) watch
    k (a.base+4*i) s v

def executeAt (a : Code) (s : State) := atPC a 0 (a.fuel s) s

def missed : Word := 4294967296

def address (s : State) := s.r 0 + low (s.r 4)*4

def readAt (m : Mem) (i : Nat) := low ((get4 m i).setWidth 64)

def finish (s : State) (v : View) (value : Word) : Option Out :=
  some ((s.set 8 value).set 0 0,s.r 30,write (s.r 5+0) value v)

def fetched (scratch : Bool) (s : State) (v : View) :=
  let addr := address s
  let p := if scratch then addr+0 else addr
  finish (if scratch then s.set 9 addr else s) ⟨v.mem,.read p.toNat :: v.cells⟩
    (readAt v.mem p.toNat)

def compareId (s : State) : State :=
  {s with wordFlags := false, zero := none, flags := some (s.r 2,s.r 3)}
def compareIndex (s : State) : State :=
  {s with wordFlags := true, zero := none, flags := some (low (s.r 4),low (s.r 1))}

-- Share the exit between the three failure edges. Separate reductions
-- prevent normalization of the entire suffix in each branch.
def endPC (a : Code) := a.words.length-4

structure Blocks (a : Code) : Prop where
  guard : ∀ s v, executeAt a s v =
    if ((s.r 2 == 0) != false) then atPC a (endPC a) 9 s v
    else if s.r 2 = s.r 3 then
      if low (s.r 4) < low (s.r 1) then atPC a 5 5 (compareIndex s) v
      else atPC a (endPC a) 5 (compareIndex s) v
    else atPC a (endPC a) 7 (compareId s) v
  hit : ∀ s v, atPC a 5 5 s v = fetched a.scratch s v
  reject : ∀ s v k, atPC a (endPC a) (k+4) s v = finish s v missed

def Runs (a : Code) :=
  ∀ s v, executeAt a s v =
    if ((s.r 2 == 0) != false) then finish s v missed
    else if s.r 2 = s.r 3 then
      if low (s.r 4) < low (s.r 1) then fetched a.scratch (compareIndex s) v
      else finish (compareIndex s) v missed
    else finish (compareId s) v missed

theorem run {a} (p : Blocks a) : Runs a := by
  intro s v
  rw [p.guard,p.hit,p.reject s v 5,p.reject _ _ 1,p.reject _ _ 3]

def hit (s : State) := s.r 2 ≠ 0 ∧ s.r 2 = s.r 3 ∧
  Staging.count (s.r 4) < Staging.count (s.r 1)

instance (s : State) : Decidable (hit s) := by unfold hit; infer_instance

def kept (a : Code) (s t : State) := ∀ i, i ≠ 0 → i ≠ 8 →
  (i ≠ 9 ∨ a.scratch = false) → t.r i = s.r i

def before (v : View) (atByte : Option Nat) : View :=
  match atByte with
  | none => v
  | some p => ⟨v.mem,.read p :: v.cells⟩

-- Exact memory, read address (if any), one isolated reply and register
-- convention, checked before using the reply in a client proof.
def Returned (a : Code) (s : State) (v : View) (atByte : Option Nat) (value : Word) :=
  ∃ t, executeAt a s v = some (t,s.r 30,write (s.r 5) value (before v atByte)) ∧
    t.r 0 = 0 ∧ kept a s t

-- No cut addresses, branch order or fixed fuel in the caller contract.
def Implements (a : Code) := ∀ (s : State) (v : View),
    if hit s then Returned a s v (some (address s).toNat) (readAt v.mem (address s).toNat)
    else Returned a s v none missed

theorem summary {a} (law : Runs a) : Implements a := by
  intro s v
  have zero (p : Word) : p+0 = p := BitVec.add_zero p
  have eq := law s v
  have keep (u : State) (w : Word) (h : u.r = s.r) : kept a s ((u.set 8 w).set 0 0) := by
    intro i e z _
    simp [State.set,e,z,h]
  have miss (u : State) (h : u.r = s.r)
      (e : executeAt a s v = finish u v missed) : Returned a s v none missed := by
    refine ⟨_,?_,rfl,keep u missed h⟩
    rw [e,finish,h,zero]; rfl
  have lt : low (s.r 4) < low (s.r 1) ↔
      Staging.count (s.r 4) < Staging.count (s.r 1) := Iff.rfl
  by_cases ok : hit s
  · rw [ite_eq_left ok]
    obtain ⟨nz,id,valid⟩ := ok
    simp only [beq_eq_false_iff_ne.mpr nz,bne_self_eq_false,Bool.false_eq_true,ite_false,
      ite_eq_left id,ite_eq_left (lt.mpr valid)] at eq
    cases sc : a.scratch
    · refine ⟨_,?_,rfl,keep (compareIndex s) (readAt v.mem (address s).toNat) rfl⟩
      rw [eq,sc]
      simp only [fetched,Bool.false_eq_true,ite_false,finish,zero]
      rfl
    refine ⟨(( (compareIndex s).set 9 (address s)).set 8 (readAt v.mem (address s).toNat)).set 0 0,
      ?_,rfl,?_⟩
    · rw [eq,sc]
      simp only [fetched,ite_true,finish,zero]
      rfl
    intro i e z extra
    have ne := extra.resolve_right (by simp [sc])
    simp [State.set,compareIndex,e,z,ne]
  rw [ite_eq_right ok]
  split at eq
  · exact miss s rfl eq
  split at eq
  · rename_i nz id
    split at eq
    · rename_i valid
      exact (ok ⟨fun h => nz (by simp [h]),id,lt.mp valid⟩).elim
    exact miss (compareIndex s) rfl eq
  exact miss (compareId s) rfl eq

end IndexRead
