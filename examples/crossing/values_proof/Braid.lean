-- @ref LLP 0049.002#revision — one buffer, two seeds from memory,
-- a different recurrence, no physical calls and a post-indexed load.
namespace Braid
open Proof Laser.Values Arm
set_option maxRecDepth 8000
set_option maxHeartbeats 6000000

def braid (a : Args) : Nat → Nat → Word → Word → Heap → K.Result
  | 0, _, _, _, h => .done (word 1) h
  | n+1, i, x, y, h =>
    let p := (a 0).addr i
    let v := h.atByte p
    if v == word 0 then .done (word 0) h else
    let u := x ^^^ v
    braid a n (i+1) u (y+u) (h.store p (y+u))

def action := K.seq [
  K.read 6 0 (K.var 5), K.set 7 (K.var 6),
  K.branch (K.eq (K.var 7) (K.lit 0)) (K.seq [K.ret (K.lit 0)]) (K.seq []),
  K.set 2 (K.xor64 (K.var 2) (K.var 7)), K.set 4 (K.plus (K.var 4) (K.var 2)),
  K.store 0 (K.var 5) (K.var 4)]

def finish := K.seq [K.ret (K.lit 1)]

theorem sourceLoop (n i : Nat) (s : K.State)
    (l : i+n ≤ (s.args 0).len) (fit : (s.args 0).len < 2^32) :
    K.follow finish (K.iterations action 5 n i s) =
      braid s.args n i (s.x 2) (s.x 4) s.h := by
  induction n generalizing s i with
  | zero => rfl
  | succ n ih =>
    have hi := small (show i < 2^32 by omega)
    have hl : i < (s.args 0).len := by omega
    rw [K.iterations, braid]
    let p := (s.args 0).addr i
    let r := s.h.atByte p
    let u := s.x 2 ^^^ r
    let v := s.x 4 + u
    let t : K.State := ⟨s.args, put (put (put (put (put s.x 5 (word i))
       6 r) 7 r) 2 u) 4 v, s.h.store p v⟩
    have one : action (s.set 5 (word i)) =
        if r == word 0 then .done (word 0) s.h else .more t := by
      by_cases hz : s.h.atByte ((s.args 0).addr i) = word 0 <;>
        simp [action, K.seq, K.follow, K.State.set, K.read, K.store, K.var, K.lit, K.set, K.ret,
          K.eq, K.branch, K.plus, K.xor64, put, hi, hl, t,u,v,p,r,hz]
    dsimp only
    rw [one]
    by_cases hzero : (s.h.atByte ((s.args 0).addr i) == word 0) = true
    · rw [ite_eq_left hzero, ite_eq_left hzero]
      rfl
    · rw [ite_eq_right hzero, ite_eq_right hzero]
      exact ih (i+1) t (by change i+1+n ≤ (s.args 0).len; omega) fit

def result (a : Args) (h : Heap) :=
  if (a 0).len < 2 then K.Result.done (word 1) h else
    braid a ((a 0).len-2) 2 (h.atByte ((a 0).addr 0)) (h.atByte ((a 0).addr 1)) h

theorem source (a : Args) (x : File) (h : Heap) (l : (a 0).valid) :
    Direct.portable ⟨a,x,h⟩ = result a h := by
  let s : K.State := ⟨a,x,h⟩
  let w := h.atByte ((a 0).addr 0)
  let v := h.atByte ((a 0).addr 1)
  let t := (((s.set 1 w).set 2 w).set 3 v).set 4 v
  have lo : (word 0).toNat = 0 := rfl
  have one : (word 1).toNat = 1 := rfl
  have two : (word 2).toNat = 2 := rfl
  have bounds := less l.1 (show 2 < 2^32 by decide)
  unfold result
  by_cases early : (a 0).len < 2
  · rw [ite_eq_left early]
    have yes : (K.lt (K.len 0) (K.lit 2)) s = true := decide_eq_true (bounds.mpr early)
    change K.follow _ (K.branch _ _ _ s) = _
    simp only [K.branch,yes,ite_true]
    rfl
  · rw [ite_eq_right early]
    have hi : 0 < (a 0).len := by omega
    have hj : 1 < (a 0).len := by omega
    have next : Direct.portable ⟨a,x,h⟩ =
        K.follow finish (K.iterations action 5 ((a 0).len-2) 2 t) := by
      unfold Direct.portable
      change K.seq [_,_,_,_,_, K.counted 5 (K.lit 2) (K.len 0) action, _] _ = _
      simp only [K.seq, K.follow, K.branch,K.lt, K.len,K.lit, decide_eq_true_eq, bounds,
        early, ite_false, K.read, lo,one,hi,hj,ite_true,K.set,K.State.set,K.counted,two, small l.1]
      rfl
    rw [next]
    exact sourceLoop _ _ t (by change 2+((a 0).len-2) ≤ (a 0).len; omega) l.1

-- @ref LLP 0049.004#revision — the projected version checks the
-- entire prefix before reading from it. The original may read one seed.
def code (p : Pins) (guardFirst : Bool := false) : List Op :=
  [.narrow 3 3, .cbz 3 15,
   if guardFirst then .dec 3 3 else .load p.a 0 true,
   if guardFirst then .cond true 15 else .dec 3 3,
   if guardFirst then .load p.a 0 true else .cond true 15,
   .load p.b 0 true, .dec 3 3, .cond true 15, .load 5 0 false, .cbz 5 17,
   .xor64 p.a p.a 5, .add p.b p.b p.a, .store p.b 0, .dec 3 3, .cond false 8,
   .mov 4 1, .ret, .mov 4 0, .ret]

def head (n : Nat) : Link := .target (if n = 0 then 15 else 8)
abbrev access (a : Args) := allowed [.edit] a

theorem machine (guardFirst : Bool) (p : Pins) (a : Args) (lv : (a 0).valid)
    (n i fuel : Nat) (s : Arm.State)
    (nlen : i+n = (a 0).len) (time : 7*n+4 ≤ fuel)
    (lr : s.lr = .outside) (ok : s.ok)
    (ptr : s.x 0 = word ((a 0).addr i)) (count : s.x 3 = word n) :
    meets (code p guardFirst) (access a) 4 (braid a n i (s.x p.a) (s.x p.b) s.h) fuel (head n) s := by
  induction n generalizing i s fuel with
  | zero =>
    obtain ⟨k, hk⟩ := Nat.exists_eq_add_of_le (show 2 ≤ fuel by omega)
    rw [Nat.add_comm] at hk
    rw [hk]
    simp [head,code,meets,step,State.set,put,lr,ok,braid]
  | succ n ih =>
    have l := lv.1
    have hi : i < (a 0).len := by omega
    have lp := addr lv (Nat.le_of_lt hi)
    have la : ∀ w, access a w ((a 0).addr i) := fun w => permit a w (j:=0) rfl hi
    have z : word 0 = 0#64 := rfl
    rw [braid]
    dsimp only
    by_cases hz : s.h.atByte ((a 0).addr i) = 0#64
    · obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le (show 4 ≤ fuel by omega)
      rw [Nat.add_comm] at hk
      rw [hk]
      simp [head, code, meets, step, State.set, put, lr, ok, ptr, lp, la, hz, z]
    · have hn := isZero (n:=n) (by omega)
      obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le (show 7 ≤ fuel by omega)
      rw [Nat.add_comm] at hk
      rw [hk]
      have back (answer : K.Result) (to : Link) (t : State)
          (entry : to = head n)
          (expected : answer = braid a n (i+1) (t.x p.a) (t.x p.b) t.h)
          (ret : t.lr = .outside) (safe : t.ok)
          (pl : t.x 0 = word ((a 0).addr (i+1))) (cl : t.x 3 = word n) :
          meets (code p guardFirst) (access a) 4 answer k to t := by
        rw [entry,expected]
        exact ih (i+1) k t (by omega) (by omega) ret safe pl cl
      simp [head, code, meets, step, State.set, put, p.separate,
        lr, ok, ptr, count, lp, la, hz, z, dec, advance, hn]
      apply back <;> simp [put,p.separate,head]

theorem ordered (p : Pins) (guardFirst : Bool) (image : decode Direct.trial.words = some (code p guardFirst)) :
    Direct.AllInputs := by
  refine ⟨by decide +kernel, code p guardFirst, image, ?_⟩
  intro a good heap x flag
  have lv := good.1 0 (.inl rfl)
  simp only [Direct.trial]
  rw [source a _ heap lv]
  obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le
    (show 8 ≤ budget [.edit] a by simp [budget])
  rw [Nat.add_comm] at hk
  rw [hk]
  change (a 0).len*16+32 = k+8 at hk
  have base : (word (a 0).base).toNat = (a 0).base := addr lv (Nat.zero_le _)
  have step0 : word (a 0).base + 8#64 = word ((a 0).addr 1) := advance _ 0
  have z : word 0 = 0#64 := rfl
  have fit := lv.1
  cases count : (a 0).len with
  | zero =>
    have clean (v : Word) : narrow (word (2^32 * (v.toNat / 2^32))) = 0#64 := by
      simpa [z] using clear (n:=0) (by decide) v
    simp [result, code, meets, step, State.set, load, put, count, clean]
  | succ n =>
    have hi : 0 < (a 0).len := by omega
    have left : access a false (a 0).base := permit a false (j:=0) rfl hi
    cases n with
    | zero =>
      have nz := isZero (n:=1) (by decide)
      cases guardFirst <;> simp [result, code, meets, step, State.set, load, put, count, clear (n:=1) (by decide),
        nz, p.separate, base, left, dec, z]
    | succ n =>
      have hj : 1 < (a 0).len := by omega
      have right : access a false ((a 0).addr 1) := permit a false (j:=0) rfl hj
      have second := addr lv (Nat.le_of_lt hj)
      have start (answer : K.Result) (to : Link) (t : State)
          (entry : to = head n) (expected : answer = braid a n 2 (t.x p.a) (t.x p.b) t.h)
          (ret : t.lr = .outside) (safe : t.ok)
          (pl : t.x 0 = word ((a 0).addr 2)) (cl : t.x 3 = word n) :
          meets (code p guardFirst) (access a) 4 answer k to t := by
        rw [entry,expected]
        exact machine guardFirst p a lv n 2 k t (by omega) (by omega) ret safe pl cl
      have hn := isZero (n:=n) (by omega)
      have hn1 := isZero (n:=n+1) (by omega)
      have hn2 := isZero (n:=n+2) (by omega)
      have hc := clear (n:=n+2) (by omega)
      cases guardFirst <;> simp [result, code, meets, step, State.set, load, put, count, hc, base, step0, second,
        hn, hn1, hn2, p.separate, left, right, dec, advance]
      all_goals
        apply start <;> simp [put,p.separate,head]
        rw [ite_eq_right (by omega)]
        rfl

theorem prove (p : Pins) (image : decode Direct.trial.words = some (code p)) :
    Direct.AllInputs := ordered p false image

end Braid
