-- @ref LLP 0049.017.010.001#revision-for-storage-identity
import Cursor
open Laser.Edit Laser.Edit.K.Product Quoted
namespace PCs
set_option maxRecDepth 8192
set_option maxHeartbeats 1200000

variable {b : Bytes} {c d : View} {v : Views} {h : Heap} {es : List Event}
  {r : Row} {p n : Nat} {w : Fin 256} {l : Nat → Nat}

theorem maskWidth (s : K.State) (n : Fin 256) (hx : s.locals 6 = n.val) :
    half table0_7 (shl (K.get 6) (K.lit 1)) s = some (desc n) := by
  unfold half shl K.binary K.get K.lit
  rw [hx]
  exact (lookup n).1

theorem one (live : p < c.len) (atPC : b (c.base+p) = w)
    (src : v 0 = c) (dst : v 1 = d) (pc : l 2 = p) (used : l 3 = n)
    (nonzero : width w ≠ 0) (fits : ¬ c.len-p < width w) (free : n < d.len)
    (advance : p + width w < limit) (incr : n+1 < limit) :
    ∃ l', l' 2 = p+width w ∧ l' 3 = n+1 ∧
      step0_0 b ⟨⟨v,h,l⟩,es⟩ =
        some (.next ⟨⟨v,write h (d.base+n) (word p),l'⟩,.wrote (d.base+n) (word p)::es⟩) := by
  have getDesc (s : K.State) (hx : s.locals 6 = w.val) := maskWidth s w hx
  have low : desc w &&& 15 = width w := rfl
  simp [step0_0, K.Product.seq, branch, K.eq, K.get, K.len, K.cmp, K.lt,
    follow, wordOp, K.set, K.State.set, K.lit, byte, src, dst, pc, used,
    live, Nat.ne_of_lt live, atPC, K.binary, K.mask, getDesc, low,
    K.sub, Nat.le_of_lt live, store, access, K.store, K.add, K.bounded,
    nonzero, fits, free, Nat.ne_of_lt free, advance, incr]


theorem badStep {e : Nat} (live : p < c.len) (atPC : b (c.base+p) = w)
    (src : v 0 = c) (dst : v 1 = d) (pc : l 2 = p) (used : l 3 = n)
    (why : error c.len d.len p n (width w) = e) (bad : e ≠ 0) :
    step0_0 b ⟨⟨v,h,l⟩,es⟩ =
      some (.result (Row.out ⟨p,n,e,w.val,h,es⟩)) := by
  have getDesc (s : K.State) (hx : s.locals 6 = w.val) := maskWidth s w hx
  have low : desc w &&& 15 = width w := rfl
  have short : c.len - p < width w ↔ c.len < p + width w := by omega
  subst e
  unfold error at bad ⊢
  repeat' first | contradiction | split at bad
  all_goals
    simp [*, step0_0, K.Product.seq, branch, K.eq, K.get, K.len, K.cmp, K.lt,
      follow, wordOp, K.set, K.State.set, K.lit, byte, Nat.ne_of_lt live,
      K.binary, K.mask, K.sub, Nat.le_of_lt live, finish, values,
      Row.out, Row.count]

def success : Op := fun f =>
  some (.result (Row.out ⟨f.state.locals 2,f.state.locals 3,0,0,f.state.heap,f.events⟩))

theorem decode (path : Scan b c d p n h es r) (safe : legal c d)
    (src : v 0 = c) (dst : v 1 = d) (count : n ≤ p) (cap : n ≤ d.len)
    (l : Nat → Nat) (pc : l 2 = p) (used : l 3 = n) :
    follow success (steps 4 (step0_0 b) n (c.len-n) ⟨⟨v,h,l⟩,es⟩) =
      some (.result r.out) := by
  induction path generalizing l with
  | @done n h es =>
    cases c.len-n with
    | zero => simp [steps, follow, success, pc, used]
    | succ k =>
      simp [steps, step0_0, K.Product.seq, branch, K.eq, K.cmp, K.get, K.len,
        leave, follow, resume, success, K.State.set, src, pc, used]
  | @failed p n h es w e live atPC why bad =>
    have rest : c.len-n = (c.len-(n+1))+1 := by omega
    rw [rest, steps]
    dsimp only
    erw [badStep live atPC src dst (l := (K.State.set ⟨v,h,l⟩ 4 n).locals)
      pc used why bad]
    rfl
  | @emit p n h es w r live atPC good tail ih =>
    obtain ⟨pos,fit,left⟩ := room good cap
    obtain ⟨l',pc',used',step⟩ := one (h := h) (es := es) live atPC src dst
      (l := (K.State.set ⟨v,h,l⟩ 4 n).locals) pc used (by omega) (by omega)
      left (Nat.lt_of_le_of_lt fit safe.1) (Nat.lt_of_le_of_lt left safe.2.1)
    have rest : c.len-n = (c.len-(n+1))+1 := by omega
    rw [rest, steps]
    dsimp only
    erw [step]
    exact ih (by omega) left l' pc' used'


def output (x : Option Flow) : Option Output := do
  let .result o ← x | none
  return o

def Supply (f : Service) : Prop :=
  ∀ (data : Bytes) (views : Views) (start : Heap) (row : Row),
    legal (views 0) (views 1) → Scan data (views 0) (views 1) 0 0 start [] row →
    f data views start = some row.out

theorem provider : Supply closed0 := by
  intro data views start row safe path
  let init := (((K.start ⟨views,start⟩).set 2 0).set 3 0).locals
  exact congrArg output (decode path safe (v := views) rfl rfl (by decide)
    (Nat.zero_le _) init rfl rfl)

theorem frame (path : Scan b c d p n h es r) (cap : n ≤ d.len) :
    n ≤ r.written ∧ r.written ≤ d.len ∧
    ∀ i, i < d.base+n ∨ d.base+r.written ≤ i → r.heap i = h i := by
  induction path with
  | done | failed => exact ⟨Nat.le_refl _,cap,fun _ _ => rfl⟩
  | @emit p n h es w r live atPC good tail ih =>
    obtain ⟨lower,upper,keep⟩ := ih (room good cap).2.2
    refine ⟨by omega,upper,fun i outside => ?_⟩
    rw [keep i (by omega)]
    simp [write,show i ≠ d.base+n by omega]

#print axioms provider
#print axioms frame
end PCs
