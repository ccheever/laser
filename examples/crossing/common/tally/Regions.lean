-- @ref LLP 0049.017.014#grouped-updates
import Wrapper

namespace Regions
open Route Lap Slot Rows

-- Byte intervals. Only starts of four-byte cells are queried.
structure Range where
  start : Nat
  bytes : Nat

def Range.has (s : Range) (a : Word) :=
  s.start ≤ a.toNat ∧ a.toNat + 4 ≤ s.start + s.bytes

def Range.away (s t : Range) :=
  s.bytes = 0 ∨ t.bytes = 0 ∨ s.start + s.bytes ≤ t.start ∨ t.start + t.bytes ≤ s.start

theorem exclude {s t : Range} {a : Word}
    (apart : s.away t) (one : s.has a) (two : t.has a) : False := by
  unfold Range.away at apart
  unfold Range.has at *
  omega

def overlay (s : Range) (part whole : Memory) : Memory :=
  fun a => if s.start ≤ a.toNat ∧ a.toNat + 4 ≤ s.start + s.bytes then part a else whole a

theorem miss {s t : Range} {a : Word} (apart : s.away t)
    (inside : t.has a) (part whole : Memory) :
    overlay s part whole a = whole a := ite_eq_right (fun h => exclude apart h inside)

theorem cells {a : Word} (fits : a.toNat + 8 ≤ 2^64) :
    let s : Range := ⟨a.toNat,8⟩
    s.has a ∧ s.has (a+4) := by
  simp only [Range.has,BitVec.toNat_add_of_lt
    (show a.toNat+(4 : Word).toNat < 2^64 by change a.toNat+4 < 2^64;omega)]
  change (_ ∧ a.toNat+4 ≤ _) ∧ a.toNat ≤ a.toNat+4 ∧ a.toNat+4+4 ≤ _
  omega

theorem outside {a : Word} {s : Range} (fits : a.toNat + 8 ≤ 2^64)
    (apart : Range.away ⟨a.toNat,8⟩ s) (m : Memory) (w : Word)
    {x : Word} (inside : s.has x) : put64 m a w x = m x := by
  have first : x ≠ a := by rintro rfl; exact exclude apart (cells fits).1 inside
  have last : x ≠ a+4 := by rintro rfl; exact exclude apart (cells fits).2 inside
  rw [put64,frame _ _ _ _ last,frame _ _ _ _ first]

def packet (r : Regs) : Range := ⟨(r 0).toNat,(low (r 1)).toNat*4⟩
def stack (r : Regs) : Range := ⟨(r 31).toNat-96,96⟩
def output (r : Regs) : Range := ⟨(r 3).toNat,8⟩

structure Layout (r : Regs) : Prop where
  frame : Wrapper.Room r
  data : (r 0).toNat + (low (r 1)).toNat * 4 < 2^64
  aligned : (r 0).toNat % 4 = 0 ∧ (r 3).toNat % 8 = 0
  result : (r 3).toNat + 8 ≤ 2^64
  localData : (stack r).away (packet r)
  localOut : (output r).away (stack r)
  outData : (output r).away (packet r)

def join (r : Regs) (m mem : Memory) := overlay (stack r) mem m

theorem preserve {r m mem} (ok : Layout r) (intact : Wrapper.Intact r mem) (w : Word) :
    Wrapper.Intact r (put64 (join r m mem) (r 3) w) := by
  have restore (a : Word) (fit : Wrapper.InFrame r a) :
      load64 (put64 (join r m mem) (r 3) w) a = load64 mem a := by
    have cell (x : Word) (h : (stack r).has x) :
        put64 (join r m mem) (r 3) w x = mem x := by
      rw [outside ok.result ok.localOut _ _ h]
      exact ite_eq_left h
    have next : (a+4).toNat = a.toNat + 4 := by
      have cap := (r 31).isLt
      unfold Wrapper.InFrame at fit
      exact BitVec.toNat_add_of_lt (by change a.toNat + 4 < 2^64;omega)
    rw [load64,cell a,cell (a+4)]
    · rfl
    all_goals
      simp only [Range.has,stack,next]
      unfold Wrapper.InFrame at fit
      omega
  have safe := (Wrapper.enough ok.frame).2.2
  let b := Wrapper.base r
  have all (a) (h : a ∈ [b+32,b+32+8,b+48,b+48+8,b+64,b+64+8]) :=
    restore a (safe a (by simp only [List.mem_cons] at h ⊢;exact .inr (.inr (.inr h))))
  dsimp only [Wrapper.Intact] at *
  rw [all (b+32) (by simp),all (b+32+8) (by simp),all (b+48) (by simp),
      all (b+48+8) (by simp),all (b+64) (by simp),all (b+64+8) (by simp)]
  exact intact

-- Compose the two views at the report cut. The store and the
-- restoring loads now execute in sequence on one shared memory.
def Return (p : Image) (r : Regs) (m mem : Memory) (word : Word) :=
  ∀ t : Regs, t 8 = word → t 19 = r 3 → t 31 = Wrapper.base r →
    ∃ u y, Stack.visit p 34 2 [36] t (join r m mem) = some u ∧
      u.stop = .atPC (p.pc 36) ∧ u.log = [.write (r 3) word] ∧
      Stack.visit p 36 5 [] u.r u.mem = some y ∧ y.stop = .back (r 30) ∧
      y.r 0 = 0 ∧ y.r 19 = r 19 ∧ y.r 20 = r 20 ∧ y.r 21 = r 21 ∧ y.r 22 = r 22 ∧
      y.r 29 = r 29 ∧ y.r 30 = r 30 ∧ y.r 31 = r 31 ∧
      y.mem = put64 (join r m mem) (r 3) word ∧ load64 y.mem (r 3) = word ∧
      ∀ a, (packet r).has a → y.mem a = m a

theorem finish {p r mem} (checked : Wrapper.Checked p) (ok : Layout r)
    (intact : Wrapper.Intact r mem) (word : Word) (m : Memory) :
    Return p r m mem word := by
  intro t value dest sp
  obtain ⟨u,y,save,pc,log,stored,read,run,link,state,zero,a,b,c,d,e,f,g⟩ :=
    Wrapper.returns checked (preserve (m:=m) ok intact word) word t value dest sp (join r m mem)
  rw [←stored] at run
  refine ⟨u,y,save,pc,log,run,link,zero,a,b,c,d,e,f,g,state,?_,?_⟩
  · rw [state,←stored];exact read
  intro addr inside
  rw [state,outside ok.result ok.outData _ _ inside]
  exact miss ok.localData inside _ _

end Regions
