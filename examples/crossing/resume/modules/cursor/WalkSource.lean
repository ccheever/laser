-- @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
import Memory
import Walk
open Laser.Edit Laser.Edit.K.Product Quoted
namespace PCs.Machine
set_option maxRecDepth 8192
set_option maxHeartbeats 1200000

variable {b : Bytes} {c d : View} {v : Views} {h : Heap} {es : List Event}
  {r : Row} {p n : Nat} {w : Fin 256} {l : Nat → Nat}

def table (b : Bytes) (t : View) (w : Fin 256) := (b (t.base+w.val)).val
variable {t : View}
theorem fastStep (live : p < c.len) (atPC : b (c.base+p) = w)
    (tab : v 2 = t) (sizeT : t.len = 256)
    (src : v 0 = c) (dst : v 1 = d) (pc : l 4 = p) (idx : l 6 = n)
    (nonzero : table b t w ≠ 0) (fits : ¬ c.len-p < table b t w) (free : n < d.len)
    (advance : p + table b t w < limit) :
    ∃ l', l' 4 = p+table b t w ∧ l' 5 = p ∧
      Authored.step0_0 b ⟨⟨v,h,l⟩,es⟩ =
        some (.next ⟨⟨v,write h (d.base+n) (word p),l'⟩,.wrote (d.base+n) (word p)::es⟩) := by
  simp [Authored.step0_0, K.Product.seq, branch, K.le, K.get, K.len, K.cmp, K.lt,
    follow, wordOp, K.set, K.State.set, K.lit, byte, src, dst, pc, idx, live,
    Nat.not_le_of_gt live, atPC, K.binary, tab, sizeT, w.isLt, ← show table b t w = (b (t.base+w.val)).val from rfl, K.plus, advance,
    K.sub, Nat.le_of_lt live, store, access, K.store, K.disj, K.eq, nonzero, fits, free]

theorem fastFail (live : p < c.len) (atPC : b (c.base+p) = w)
    (tab : v 2 = t) (sizeT : t.len = 256)
    (src : v 0 = c) (pc : l 4 = p) (free : n < d.len)
    (bad : error c.len d.len p n (table b t w) ≠ 0) :
    Authored.step0_0 b ⟨⟨v,h,l⟩,es⟩ = some (.result ⟨[limit],h,es⟩) := by
  have fails : table b t w = 0 ∨ c.len-p < table b t w := by
    unfold error at bad
    repeat' first | omega | split at bad
  rcases fails with zero | short <;>
    simp [*, Authored.step0_0, K.Product.seq, branch, K.le, K.get, K.len, K.cmp, K.lt,
      follow, wordOp, K.set, K.State.set, K.lit, byte, Nat.not_le_of_gt live,
      K.binary, w.isLt, ← show table b t w = (b (t.base+w.val)).val from rfl, K.sub, Nat.le_of_lt live, K.disj, K.eq,
      finish, values, limit]

def stop : Op := K.Product.seq [
  branch (K.eq (K.get 4) (K.len 0)) [finish [K.get 5]] [],
  finish [K.lit limit]]

theorem bounded (path : ScanWith (table b t) b c d p n h es r) (safe : legal c d)
    (tab : v 2 = t) (sizeT : t.len = 256)
    (src : v 0 = c) (dst : v 1 = d) (count : n ≤ p) (cap : n ≤ d.len)
    (l : Nat → Nat) (pc : l 4 = p) (saved : l 5 = last d n h) :
    follow stop (steps 6 (Authored.step0_0 b) n (min c.len d.len - n) ⟨⟨v,h,l⟩,es⟩) =
      some (.result (r.fused d)) := by
  induction path generalizing l with
  | @done n h es =>
    cases min c.len d.len - n with
    | zero =>
      simp [steps, follow, stop, K.Product.seq, branch, K.eq, K.cmp, K.len, K.get,
        src, pc, saved, finish, values, Row.fused, Row.see, Row.count]
    | succ k =>
      simp [steps, Authored.step0_0, K.Product.seq, branch, K.le, K.cmp, K.get, K.len,
        follow, resume, K.State.set, src, pc, saved, finish, values, Row.fused,
        Row.see, Row.count]
  | @failed p n h es w e live atPC why bad =>
    by_cases full : n = d.len
    · have rest : min c.len d.len - n = 0 := by omega
      simp [rest, steps, follow, stop, K.Product.seq, branch, K.eq, K.cmp, K.len, K.get,
        src, pc, Nat.ne_of_lt live, finish, values, K.lit, Row.fused, Row.see,
        Row.count, bad, last]
    have rest : min c.len d.len-n = (min c.len d.len-(n+1))+1 := by omega
    rw [rest, steps]
    dsimp only
    erw [fastFail live atPC tab sizeT src (l := (K.State.set ⟨v,h,l⟩ 6 n).locals)
      pc (show n < d.len by omega) (by rwa [why])]
    simp [follow, resume, Row.fused, Row.see, Row.count, bad, last]
  | @emit p n h es w r live atPC good tail ih =>
    obtain ⟨pos,fit,left⟩ := room good cap
    obtain ⟨l',pc',saved',step⟩ := fastStep (h := h) (es := es) live atPC tab sizeT src dst
      (l := (K.State.set ⟨v,h,l⟩ 6 n).locals) pc rfl (by omega) (by omega)
      left (Nat.lt_of_le_of_lt fit safe.1)
    have rest : min c.len d.len-n = (min c.len d.len-(n+1))+1 := by omega
    rw [rest, steps]
    dsimp only
    erw [step]
    apply ih (by omega) left l' pc'
    have bound : p < 2^32 := Nat.lt_trans live safe.1
    simp [last, write, saved', BitVec.toNat_ofNat, Nat.mod_eq_of_lt bound]


theorem supplied (sizeT : (v 2).len = 256) (safe : legal (v 0) (v 1)) (path : ScanWith (table b (v 2)) b (v 0) (v 1) 0 0 h [] r) :
    Authored.closed0 b v h = some (r.fused (v 1)) := by
  let s := (K.start ⟨v,h⟩).set 3 (v 0).len
  let init (t : K.State) := ((t.set 4 0).set 5 limit).locals
  have result (t : K.State) :=
    congrArg output (bounded path safe (v := v) rfl sizeT rfl rfl (by decide)
      (Nat.zero_le _) (init t) rfl rfl)
  by_cases small : (v 1).len < (v 0).len
  · have yes : decide ((v 1).len < (v 0).len) = true := decide_eq_true small
    have pr := result (s.set 3 (v 1).len)
    rw [Nat.min_eq_right (Nat.le_of_lt small)] at pr
    simp only [Authored.closed0, Authored.open0, K.ne, K.lit, sizeT, show (256 != (256 : Nat)) = false from rfl,
      ite_false, Bool.false_eq_true, K.Product.run, K.Product.seq, wordOp, K.set, K.len,
      branch, K.lt, K.cmp, K.get, K.start, K.State.set, follow, yes, Option.bind_some, pure, bind, ite_true]
    exact pr
  · have no : decide ((v 1).len < (v 0).len) = false := decide_eq_false small
    have pr := result s
    rw [Nat.min_eq_left (Nat.le_of_not_lt small)] at pr
    simp only [Authored.closed0, Authored.open0, K.ne, K.lit, sizeT, show (256 != (256 : Nat)) = false from rfl,
      ite_false, Bool.false_eq_true, K.Product.run, K.Product.seq, wordOp, K.set, K.len,
      branch, K.lt, K.cmp, K.get, K.start, K.State.set, follow, no, Option.bind_some, pure, bind,
      ite_true]
    exact pr
theorem rejected (b : Bytes) (v : Views) (h : Heap) (wrong : (v 2).len ≠ 256) :
    Authored.closed0 b v h = some ⟨[limit],h,[]⟩ := by
  simp [Authored.closed0, Authored.open0, K.Product.run, K.Product.seq, K.start,
    branch, K.ne, K.lit, K.len, K.cmp, wrong, finish, values, follow, limit]

#print axioms supplied
#print axioms rejected
end PCs.Machine
