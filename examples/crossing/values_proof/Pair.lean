-- @ref LLP 0049.002#revision — one recurrence for both physical
-- schedules, both placements and the quotation of the ordinary helper.
namespace Pairs
open Proof Laser.Values
set_option maxHeartbeats 6000000
set_option maxRecDepth 8000

def pairs (a : Args) : Nat → Nat → Word → Word → Heap → K.Result
  | 0, _, _, _, h => .done (word 1) h
  | n+1, i, x, y, h =>
    let p := (a 0).addr i
    let q := (a 1).addr i
    let r := h.atByte q
    if r == word 0 then .done (word 0) h else
    let u := x ^^^ h.atByte p
    let v := y + r + u
    pairs a n (i+1) u v ((h.store p v).store q u)

-- Factor the counted body out of Direct.portable by definitional
-- equality. If the quoted K changes, the entry proof must still match.
def action : K.Cmd := K.seq [
  K.read 6 0 (K.var 5), K.set 7 (K.var 6),
  K.read 8 1 (K.var 5), K.set 9 (K.var 8),
  K.branch (K.eq (K.var 9) (K.lit 0)) (K.seq [K.ret (K.lit 0)]) (K.seq []),
  K.set 10 (K.call (K.xor64 (K.var 0) (K.var 1)) [K.var 2, K.var 7]),
  K.set 2 (K.var 10), K.set 3 (K.plus (K.plus (K.var 3) (K.var 9)) (K.var 2)),
  K.store 0 (K.var 5) (K.var 3), K.store 1 (K.var 5) (K.var 2)]

def finish := K.seq [K.ret (K.lit 1)]

theorem sourceLoop (n i : Nat) (s : K.State)
    (l : i+n ≤ (s.args 0).len) (r : i+n ≤ (s.args 1).len)
    (fit : (s.args 0).len < 2^32) :
    K.follow finish (K.iterations action 5 n i s) =
      pairs s.args n i (s.x 2) (s.x 3) s.h := by
  induction n generalizing s i with
  | zero => rfl
  | succ n ih =>
    have hi := small (show i < 2^32 by omega)
    have hl : i < (s.args 0).len := by omega
    have hr : i < (s.args 1).len := by omega
    rw [K.iterations, pairs]
    let p := (s.args 0).addr i
    let q := (s.args 1).addr i
    let rword := s.h.atByte q
    let u := s.x 2 ^^^ s.h.atByte p
    let v := s.x 3 + rword + u
    let t : K.State := ⟨s.args, put (put (put (put (put (put (put (put s.x 5 (word i))
       6 (s.h.atByte p)) 7 (s.h.atByte p)) 8 rword) 9 rword) 10 u) 2 u) 3 v,
       (s.h.store p v).store q u⟩
    have one : action (s.set 5 (word i)) =
        if rword == word 0 then .done (word 0) s.h else .more t := by
      by_cases hz : s.h.atByte ((s.args 1).addr i) = word 0 <;>
        simp [action, K.seq, K.follow, K.State.set, K.read, K.store, K.var, K.lit, K.set, K.ret,
          K.eq, K.branch, K.call, K.plus, K.xor64, put, hi, hl, hr, t,u,v,p,q,rword,hz]
    dsimp only
    rw [one]
    by_cases hzero : (s.h.atByte ((s.args 1).addr i) == word 0) = true
    · rw [ite_eq_left hzero, ite_eq_left hzero]
      rfl
    · rw [ite_eq_right hzero, ite_eq_right hzero]
      exact ih (i+1) t (by change i+1+n ≤ (s.args 0).len; omega)
        (by change i+1+n ≤ (s.args 1).len; omega) fit

theorem source (a : Args) (x : File) (h : Heap)
    (l : (a 0).valid) (r : (a 1).valid) :
    Direct.portable ⟨a,x,h⟩ =
      pairs a (min (a 0).len (a 1).len) 0 (word 3) (word 7) h := by
  let s : K.State := ⟨a,x,h⟩
  let initial := ((s.set 2 (word 3)).set 3 (word 7)).set 4 (word (a 0).len)
  change K.follow (K.seq [K.counted 5 (K.lit 0) (K.var 4) action, K.ret (K.lit 1)])
    (if decide (word (a 1).len < word (a 0).len)
      then K.Result.more (initial.set 4 (word (a 1).len)) else K.Result.more initial) = _
  simp only [decide_eq_true_eq,less r.1 l.1]
  have zero : (word 0).toNat = 0 := rfl
  by_cases c : (a 1).len < (a 0).len
  · simp only [c, ite_true, Nat.min_eq_right (Nat.le_of_lt c)]
    let t := initial.set 4 (word (a 1).len)
    have bound : (t.x 4).toNat = (a 1).len := small r.1
    change K.follow finish (K.iterations action 5 ((t.x 4).toNat - (word 0).toNat) (word 0).toNat t) = _
    rw [bound, zero, Nat.sub_zero]
    exact sourceLoop (a 1).len 0 t (by simpa [t,initial,s,K.State.set] using (Nat.le_of_lt c))
      (by simp [t,initial,s,K.State.set]) l.1
  · have le := Nat.le_of_not_lt c
    simp only [c, ite_false, Nat.min_eq_left le]
    have bound : (initial.x 4).toNat = (a 0).len := small l.1
    change K.follow finish (K.iterations action 5 ((initial.x 4).toNat - (word 0).toNat) (word 0).toNat initial) = _
    rw [bound, zero, Nat.sub_zero]
    exact sourceLoop (a 0).len 0 initial (by simp [initial,s,K.State.set])
      (by simpa [initial,s,K.State.set] using le) l.1

end Pairs

namespace Pairs
open Proof Laser.Values Arm
set_option maxRecDepth 8000
set_option maxHeartbeats 6000000

def code (short : Bool) (p : Pins) : List Op :=
  let body : List Op := [.xor64 p.a p.a 5, .add p.b p.b 6, .add p.b p.b p.a, .ret]
  let exit : List Op := [.mov 4 1, .ret, .mov 4 0, .ret]
  let seed : List Op := [.mov p.a 3, .mov p.b 7, .narrow 2 2]
  seed ++ (if short then
    [.cbz 2 14, .load 5 0 false, .load 6 1 false, .cbz 6 16, .save,
     .call 18, .restore, .store p.b 0, .store p.a 1, .dec 2 2, .cond false 4]
  else
    [.narrow 3 3, .cbz 2 17, .load 5 0 false, .cbz 3 17, .load 6 1 false,
     .cbz 6 19, .save, .call 21, .restore, .store p.b 0, .store p.a 1,
     .dec 3 3, .dec 2 2, .cond false 5]) ++ exit ++ body

def head (short : Bool) (n : Nat) : Link :=
  .target (if n = 0 then (if short then 14 else 17) else (if short then 4 else 5))

abbrev access (a : Args) := allowed [.edit,.edit] a

theorem exit (s : Arm.State) (lr : s.lr = .outside) (ok : s.ok)
    (short : Bool) (p : Pins) (a : Args) (fuel : Nat) :
    meets (code short p) (access a) 4 (.done (word 1) s.h) (fuel+2) (head short 0) s := by
  cases short <;> simp [head, code, meets, step, State.set, put, lr, ok]
theorem machine (short : Bool) (p : Pins) (a : Args)
    (lv : (a 0).valid) (rv : (a 1).valid)
    (n m i fuel : Nat) (s : Arm.State)
    -- A caller can supply a shorter count. The heap and permissions
    -- still describe the original, unclipped views.
    (nlen : i+n ≤ (a 0).len) (mlen : i+m = (a 1).len)
    (shape : short = true → n ≤ m)
    (time : 16*n+4 ≤ fuel)
    (lr : s.lr = .outside) (ok : s.ok)
    (left : s.x 0 = word ((a 0).addr i)) (right : s.x 1 = word ((a 1).addr i))
    (count : s.x 2 = word n) (other : short = false → s.x 3 = word m) :
    meets (code short p) (access a) 4 (pairs a (min n m) i (s.x p.a) (s.x p.b) s.h)
      fuel (head short n) s := by
  induction n generalizing i m s fuel with
  | zero =>
    obtain ⟨k, hk⟩ := Nat.exists_eq_add_of_le (show 2 ≤ fuel by omega)
    rw [Nat.add_comm] at hk
    rw [hk, Nat.zero_min]
    exact exit s lr ok short p a k
  | succ n ih =>
    have l := lv.1
    have r := rv.1
    have hi : i < (a 0).len := by omega
    have lp := addr lv (Nat.le_of_lt hi)
    have la : ∀ w, access a w ((a 0).addr i) := fun w => permit a w (j:=0) rfl hi
    have z : word 0 = 0 := rfl
    cases m with
    | zero =>
      have hc : short = false := by cases short <;> simp at shape ⊢
      subst short
      obtain ⟨k, hk⟩ := Nat.exists_eq_add_of_le (show 4 ≤ fuel by omega)
      rw [Nat.add_comm] at hk
      rw [hk, Nat.min_zero]
      simp [pairs, head, code, meets, step, State.set, put, lr, ok, left, lp, la, other rfl, z]
    | succ m =>
      have hj : i < (a 1).len := by omega
      have rp := addr rv (Nat.le_of_lt hj)
      have ra : ∀ w, access a w ((a 1).addr i) := fun w => permit a w (j:=1) rfl hj
      have nz := nonzero (i:=m+1) (by omega) (by omega)
      have live : word (m+1) ≠ 0#64 := by simpa using nz
      have body : min (n+1) (m+1) = min n m + 1 := by omega
      rw [body, pairs]
      dsimp only
      by_cases hz : s.h.atByte ((a 1).addr i) = 0#64
      · obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le (show 6 ≤ fuel by omega)
        rw [Nat.add_comm] at hk
        rw [hk]
        cases short
        · simp [head, code, meets, step, State.set, put, lr, ok, left, right, lp, rp, la, ra, other rfl, live, hz, z]
        · simp [head, code, meets, step, State.set, put, lr, ok, left, right, lp, rp, la, ra, hz, z]
      · have hn := isZero (n:=n) (by omega)
        obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le
          (show (if short then 14 else 16) ≤ fuel by split <;> omega)
        rw [Nat.add_comm] at hk
        rw [hk]
        have leftCount : i+1+n ≤ (a 0).len := by omega
        have rightCount : i+1+m = (a 1).len := by omega
        have enough : short = true → n ≤ m := by simpa using shape
        have ht : 16*n+4 ≤ k := by split at hk <;> omega
        have back (answer : K.Result) (to : Link) (t : State)
            (entry : to = head short n)
            (expected : answer = pairs a (min n m) (i+1) (t.x p.a) (t.x p.b) t.h)
            (ret : t.lr = .outside) (safe : t.ok)
            (pl : t.x 0 = word ((a 0).addr (i+1))) (pr : t.x 1 = word ((a 1).addr (i+1)))
            (cl : t.x 2 = word n) (cr : short = false → t.x 3 = word m) :
            meets (code short p) (access a) 4 answer k to t := by
          rw [entry, expected]
          exact ih m (i+1) k t leftCount rightCount enough ht ret safe pl pr cl cr
        cases short
        · simp [head, code, meets, step, State.set, put, p.separate,
            lr, ok, left, right, count, lp, rp, la, ra, other rfl, live, hz, z, dec, advance, hn]
          apply back <;> simp [put,p.separate,head]
        · simp [head, code, meets, step, State.set, put, p.separate,
            lr, ok, left, right, count, lp, rp, la, ra, hz, z, dec, advance, hn]
          apply back <;> simp [put,p.separate,head]

-- @ref LLP 0049.002#caller-review-revision — the short schedule
-- counts down the left view. The right view can be longer.
def fits (short : Bool) (a : Args) :=
  inputs Direct.trial.modes .all a ∧ (short = true → (a 0).len ≤ (a 1).len)

theorem covers (short : Bool) (p : Pins)
    (image : decode Direct.trial.words = some (code short p)) :
    ClaimWhere Direct.trial (fits short) := by
  refine ⟨by decide +kernel, code short p, image, ?_⟩
  intro a good heap x flag
  have lv := good.1.1 0 (.inl rfl)
  have rv := good.1.1 1 (.inl rfl)
  have both := good.2
  simp only [Direct.trial]
  rw [source a _ heap lv rv]
  obtain ⟨k,hk⟩ := Nat.exists_eq_add_of_le
    (show (if short then 4 else 5) ≤ budget [.edit,.edit] a by
      simp [budget]; split <;> omega)
  rw [Nat.add_comm] at hk
  rw [hk]
  have time : 16*(a 0).len+4 ≤ k := by
    change ((a 0).len + (a 1).len)*16 + 32 = k + (if short then 4 else 5) at hk
    split at hk <;> omega
  have start (result : K.Result) (entry : Link) (s : Arm.State)
      (pc : entry = head short (a 0).len)
      (vals : result = pairs a (min (a 0).len (a 1).len) 0 (s.x p.a) (s.x p.b) s.h)
      (ret : s.lr = .outside) (ok : s.ok)
      (pl : s.x 0 = word (a 0).base) (pr : s.x 1 = word (a 1).base)
      (cl : s.x 2 = word (a 0).len) (cr : short = false → s.x 3 = word (a 1).len) :
      meets (code short p) (access a) 4 result k entry s := by
    rw [pc, vals]
    exact machine short p a lv rv _ _ 0 k s (Nat.le_of_eq (Nat.zero_add _)) (Nat.zero_add _) both
      time ret ok pl pr cl cr
  cases short
  · simp [code,meets,step,State.set,load,put,p.separate,clear lv.1,clear rv.1,isZero lv.1]
    apply start <;> simp [put,p.separate,head]
  · simp [code,meets,step,State.set,load,put,p.separate,clear lv.1,isZero lv.1]
    apply start <;> simp [put,p.separate,head]

theorem prove (short : Bool) (p : Pins)
    (image : decode Direct.trial.words = some (code short p)) :
    Claim Direct.trial (if short then .equal else .all) := by
  obtain ⟨layout,c,h,run⟩ := covers short p image
  refine ⟨layout,c,h,?_⟩
  intro a ok
  apply run
  refine ⟨⟨ok.1,by simp⟩,?_⟩
  intro yes
  exact Nat.le_of_eq (ok.2 (by simp [yes]) 0 1 (.inl rfl) (.inl rfl))

end Pairs
