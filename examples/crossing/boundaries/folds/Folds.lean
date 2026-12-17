-- @ref LLP 0049.012.002#revision — independent mathematical
-- obligations for the three generated roots, in request order.
namespace Laser.Machine.Caller

private abbrev ref := applyBlock portable

-- Expose modular arithmetic on each byte independently of decoding.
theorem byte_sum (x y : Word) (i : Nat) (hi : i < 8) :
    (lane (byteAdd x y) i).toNat = ((lane x i).toNat + (lane y i).toNat) % 256 := by
  rw [byteAdd, lane_pack _ _ hi, BitVec.toNat_ofNat]


set_option maxRecDepth 4096 in
theorem mix_ok (f : Nat) (a b x y : Word) :
    fn0_5 ref f a b [x,y] = some (byteAdd a x, byteAdd b y) := by rfl

private def inc (a w x : Word) := byteAdd a (byteAdd (bytePop w) (bytePop x))

set_option maxRecDepth 8192 in
theorem duo_ok (f : Nat) (a b c d s t u v w x y z : Word) :
    fn0_7 ref f a b c d [s,t,u,v,w,x,y,z] =
      some (inc a s w, inc b t x, inc c u y, inc d v z) := by rfl

private def total (a b c d : Word) :=
  (byteTotal a 8 + byteTotal b 8) + (byteTotal c 8 + byteTotal d 8)

set_option maxRecDepth 4096 in
theorem both_ok (f : Nat) (a b c d : Word) :
    fn0_8 ref f a b c d = some (BitVec.ofNat 64 (total a b c d)) := by
  have h : fn0_8 ref f a b c d = some (
      (BitVec.ofNat 64 (byteTotal a 8) + BitVec.ofNat 64 (byteTotal b 8)) +
      (BitVec.ofNat 64 (byteTotal c 8) + BitVec.ofNat 64 (byteTotal d 8))) := by rfl
  rw [h, total, BitVec.ofNat_add, BitVec.ofNat_add, BitVec.ofNat_add]

set_option maxRecDepth 4096 in
theorem split_ok (f : Nat) (a b c d : Word) :
    fn0_0 ref f 0 0 0 0 [a,b,c,d] = some
      (byteAdd 0 (bytePop a), byteAdd 0 (bytePop b),
       byteAdd 0 (bytePop c), byteAdd 0 (bytePop d)) := by rfl


-- On pairs of words, update the even and odd checksums independently.
def checksum (a b : Word) : List Word → Word × Word
  | x :: y :: xs => checksum (byteAdd a x) (byteAdd b y) xs
  | _ => (a,b)

private theorem checksum_loop (xs : List Word) (small : xs.length < 2^32)
    (f fuel i : Nat) (a b : Word) (rest : List Word) (suffixEq : xs.drop i = rest)
    (size : i + rest.length = xs.length) (even : rest.length % 2 = 0)
    (enough : rest.length < fuel) :
    iterate (fn0_6_turn0 ref f xs xs.length) fuel (a,b,i) =
      some ((checksum a b rest).1, (checksum a b rest).2, xs.length) := by
  induction fuel generalizing i a b rest with
  | zero => omega
  | succ n ih =>
    have le : i ≤ xs.length := by omega
    rw [iterate]
    cases rest with
    | nil =>
      simp only [List.length_nil, Nat.add_zero] at size
      subst i
      simp [fn0_6_turn0, minus, checksum]
    | cons x rest =>
      cases rest with
      | nil => simp at even
      | cons y rest =>
        simp only [List.length_cons] at even size enough
        have step : i + 2 ≤ xs.length := by omega
        have pos : xs.length - i ≥ 2 := by omega
        have drop : xs.drop (i+2) = rest := by rw [← List.drop_drop, suffixEq]; rfl
        have go := ih (i+2) (byteAdd a x) (byteAdd b y) rest drop (by omega) (by omega) (by omega)
        simp [fn0_6_turn0, minus, le, pos, requireTrue, plus, show i+2 < 2^32 by omega,
          suffix, first, suffixEq, checksum, mix_ok, go]


theorem checksum_result (xs : List Word) (a b which : Word)
    (small : xs.length < 2^32) (even : xs.length % 2 = 0) :
    entry1 (applyBlock machine) (xs.length + 1) xs a b which =
      some (if which = 0 then (checksum a b xs).1 else (checksum a b xs).2) := by
  rw [entry1_equivalent]
  have run := checksum_loop xs small (xs.length + 1) (xs.length + 1) 0 a b xs
    (by simp) (by simp) even (by omega)
  change entry1 ref _ _ _ _ _ = _
  simp [entry1, fn0_6, requireTrue, modulo, small, even, run]
  split <;> rfl

-- The independent answer counts bits, with no grouping or packed lanes.
def count (xs : List Word) := (xs.map (ones 64)).sum

private theorem inc_ok (a w x : Word) (n : Nat) (ha : bounded a n) (safe : n+16 < 256) :
    bounded (inc a w x) (n + 16) ∧
    byteTotal (inc a w x) 8 = byteTotal a 8 + (ones 64 w + ones 64 x) := by
  obtain ⟨hp,hq⟩ := combine _ _ 8 8 (pop w).1 (pop x).1 (by decide)
  have h := combine a _ n 16 ha hp safe
  rw [hq, (pop w).2, (pop x).2] at h
  exact h

private theorem eight (l : List Word) (h : 8 ≤ l.length) :
    ∃ s t u v w x y z rest, l = s::t::u::v::w::x::y::z::rest := by
  obtain _ | ⟨s,l⟩ := l
  · simp at h
  obtain _ | ⟨t,l⟩ := l
  · simp at h
  obtain _ | ⟨u,l⟩ := l
  · simp at h
  obtain _ | ⟨v,l⟩ := l
  · simp at h
  obtain _ | ⟨w,l⟩ := l
  · simp at h
  obtain _ | ⟨x,l⟩ := l
  · simp at h
  obtain _ | ⟨y,l⟩ := l
  · simp at h
  obtain _ | ⟨z,l⟩ := l
  · simp at h
  exact ⟨s,t,u,v,w,x,y,z,l,rfl⟩


private theorem inner (xs : List Word) (small : xs.length ≤ 120)
    (f fuel i : Nat) (a b c d : Word) (rest : List Word)
    (suffixEq : xs.drop i = rest) (size : i + rest.length = xs.length)
    (aligned : rest.length % 8 = 0) (enough : rest.length < fuel)
    (ha : bounded a (i*2)) (hb : bounded b (i*2))
    (hc : bounded c (i*2)) (hd : bounded d (i*2)) :
    ∃ p q r s, iterate (fn0_9_turn0 ref f xs xs.length) fuel (a,b,c,d,i) =
      some (p,q,r,s,xs.length) ∧ total p q r s = total a b c d + count rest := by
  induction fuel generalizing i a b c d rest with
  | zero => omega
  | succ n ih =>
    rw [iterate]
    by_cases zero : rest.length = 0
    · have stop : i = xs.length := by omega
      subst i
      rw [List.length_eq_zero_iff.mp zero]
      refine ⟨a,b,c,d,?_,by simp [count]⟩
      simp [fn0_9_turn0, minus]
    obtain ⟨s,t,u,v,w,x,y,z,rest,rfl⟩ := eight rest (by omega)
    simp only [List.length_cons] at aligned enough size
    have le : i ≤ xs.length := by omega
    have pos : xs.length - i ≥ 8 := by omega
    have drop : xs.drop (i+8) = rest := by rw [← List.drop_drop, suffixEq]; rfl
    have safe : i*2 + 16 < 256 := by omega
    obtain ⟨ba,sa⟩ := inc_ok a s w _ ha safe
    obtain ⟨bb,sb⟩ := inc_ok b t x _ hb safe
    obtain ⟨bc,sc⟩ := inc_ok c u y _ hc safe
    obtain ⟨bd,sd⟩ := inc_ok d v z _ hd safe
    rw [show i*2+16 = (i+8)*2 by omega] at ba bb bc bd
    obtain ⟨p,q,r,h,go,value⟩ :=
      ih (i+8) _ _ _ _ rest drop (by omega) (by omega) (by omega) ba bb bc bd
    refine ⟨p,q,r,h,?_,?_⟩
    · simp [fn0_9_turn0, minus, le, pos, requireTrue, plus, show i+8 < 2^32 by omega,
        suffix, first, suffixEq, duo_ok, go]
    · rw [value]
      simp only [total,sa,sb,sc,sd,count,List.map_cons,List.sum_cons]
      omega


set_option maxRecDepth 4096 in
private theorem split_step (f : Nat) (a b c d w x y z : Word) :
    fn0_0 ref f a b c d [w,x,y,z] = some
      (byteAdd a (bytePop w), byteAdd b (bytePop x),
       byteAdd c (bytePop y), byteAdd d (bytePop z)) := by rfl

private theorem finish_step (f : Nat) (a b : Word) :
    fn0_1 ref f a b = some (BitVec.ofNat 64 (byteTotal a 8 + byteTotal b 8)) := by
  rw [BitVec.ofNat_add]
  rfl

private theorem update (a w : Word) (n : Nat) (ha : bounded a n) (safe : n+8 < 256) :
    bounded (byteAdd a (bytePop w)) (n+8) ∧
    byteTotal (byteAdd a (bytePop w)) 8 = byteTotal a 8 + ones 64 w := by
  have h := combine a _ n 8 ha (pop w).1 safe
  rw [(pop w).2] at h
  exact h

private theorem four (l : List Word) (h : 4 ≤ l.length) :
    ∃ w x y z rest, l = w::x::y::z::rest := by
  obtain _ | ⟨w,l⟩ := l
  · simp at h
  obtain _ | ⟨x,l⟩ := l
  · simp at h
  obtain _ | ⟨y,l⟩ := l
  · simp at h
  obtain _ | ⟨z,l⟩ := l
  · simp at h
  exact ⟨w,x,y,z,l,rfl⟩

private theorem slow_inner (xs : List Word) (small : xs.length ≤ 124)
    (f fuel i : Nat) (a b c d : Word) (rest : List Word)
    (suffixEq : xs.drop i = rest) (size : i + rest.length = xs.length)
    (aligned : rest.length % 4 = 0) (enough : rest.length < fuel)
    (ha : bounded a (i*2)) (hb : bounded b (i*2))
    (hc : bounded c (i*2)) (hd : bounded d (i*2)) :
    ∃ p q r s, iterate (fn0_2_turn0 ref f xs xs.length) fuel (a,b,c,d,i) =
      some (p,q,r,s,xs.length) ∧ total p q r s = total a b c d + count rest := by
  induction fuel generalizing i a b c d rest with
  | zero => omega
  | succ n ih =>
    rw [iterate]
    by_cases zero : rest.length = 0
    · have stop : i = xs.length := by omega
      subst i
      rw [List.length_eq_zero_iff.mp zero]
      refine ⟨a,b,c,d,?_,by simp [count]⟩
      simp [fn0_2_turn0, minus]
    obtain ⟨w,x,y,z,rest,rfl⟩ := four rest (by omega)
    simp only [List.length_cons] at aligned enough size
    have le : i ≤ xs.length := by omega
    have pos : xs.length - i ≥ 4 := by omega
    have drop : xs.drop (i+4) = rest := by rw [← List.drop_drop, suffixEq]; rfl
    have safe : i*2 + 8 < 256 := by omega
    obtain ⟨ba,sa⟩ := update a w _ ha safe
    obtain ⟨bb,sb⟩ := update b x _ hb safe
    obtain ⟨bc,sc⟩ := update c y _ hc safe
    obtain ⟨bd,sd⟩ := update d z _ hd safe
    rw [show i*2+8 = (i+4)*2 by omega] at ba bb bc bd
    obtain ⟨p,q,r,h,go,value⟩ :=
      ih (i+4) _ _ _ _ rest drop (by omega) (by omega) (by omega) ba bb bc bd
    refine ⟨p,q,r,h,?_,?_⟩
    · simp [fn0_2_turn0, minus, le, pos, requireTrue, plus, show i+4 < 2^32 by omega,
        suffix, first, suffixEq, split_step, go]
    · rw [value]
      simp only [total,sa,sb,sc,sd,count,List.map_cons,List.sum_cons]
      omega


private theorem clear : bounded 0 0 := by intro i _; simp [lane]

private theorem partition_count (xs : List Word) (n : Nat) :
    count (xs.take n) + count (xs.drop n) = count xs := by
  unfold count
  rw [← List.sum_append, ← List.map_append, List.take_append_drop]

-- One progress and exact-coverage argument for both batching policies.
private theorem batches_run (xs : List Word) (width : Nat)
    (step : Nat × Word → Option (Option (Nat × Word)))
    (stop : ∀ acc, step (xs.length,acc) = some none)
    (advance : ∀ i acc, i < xs.length → (xs.length-i) % width = 0 →
      ∃ n, 0 < n ∧ i+n ≤ xs.length ∧ (xs.length-(i+n)) % width = 0 ∧
        step (i,acc) = some (some (i+n,acc + BitVec.ofNat 64 (count ((xs.drop i).take n)))))
    (fuel i : Nat) (acc : Word) (range : i ≤ xs.length)
    (aligned : (xs.length-i) % width = 0) (enough : xs.length-i < fuel) :
    iterate step fuel (i,acc) =
      some (xs.length, acc + BitVec.ofNat 64 (count (xs.drop i))) := by
  induction fuel generalizing i acc with
  | zero => omega
  | succ k ih =>
    rw [iterate]
    by_cases done : i = xs.length
    · subst i
      simp [stop,count]
    obtain ⟨n,pos,le,align,turn⟩ := advance i acc (by omega) aligned
    rw [turn]
    have next := ih (i+n) (acc + BitVec.ofNat 64 (count ((xs.drop i).take n))) le align (by omega)
    simp only [next, BitVec.add_assoc, ← BitVec.ofNat_add, ← List.drop_drop, partition_count]

private theorem outer (xs : List Word) (small : xs.length < 2^32)
    (f fuel i : Nat) (acc : Word) (range : i ≤ xs.length)
    (aligned : (xs.length-i) % 8 = 0) (enough : xs.length-i < fuel)
    (nested : xs.length < f) :
    iterate (fn0_9_turn1 ref f xs xs.length) fuel (i,acc) =
      some (xs.length, acc + BitVec.ofNat 64 (count (xs.drop i))) := by
  apply batches_run xs 8 _ _ _ fuel i acc range aligned enough
  · intro t
    simp [fn0_9_turn1]
  · intro i acc pos aligned
    let n := if xs.length - i > 120 then 120 else xs.length - i
    have bounds : 0 < n ∧ n ≤ 120 ∧ n ≤ xs.length-i ∧ n % 8 = 0 := by
      unfold n
      split <;> omega
    let part := (xs.drop i).take n
    have valid : n ≤ (xs.drop i).length := by rw [List.length_drop]; omega
    have len : part.length = n := by simp [part, Nat.min_eq_left bounds.2.2.1]
    obtain ⟨a,b,c,d,run,res⟩ := inner part (by omega) f f 0 0 0 0 0 part
      (by simp) (by simp) (by omega) (by omega) clear clear clear clear
    rw [show total 0 0 0 0 = 0 by rfl, Nat.zero_add] at res
    refine ⟨n,by omega,by omega,by omega,?_⟩
    have range : i ≤ xs.length := by omega
    have wrap : (i+n) % 2^32 = i+n := Nat.mod_eq_of_lt (by omega)
    have get : first (xs.drop i) n = some part := ite_eq_left valid
    by_cases big : xs.length - i > 120
    all_goals
      first
      | have e : n = 120 := ite_eq_left big
        rw [e] at get wrap
      | have e : n = xs.length - i := ite_eq_right big
        rw [e] at get wrap
    all_goals
      simp only [fn0_9_turn1, decide_eq_true_eq, pos, requireTrue, range, minus, suffix,
        ite_true, ite_false, big, Option.bind_eq_bind, Option.bind_some, Option.pure_def, get,
        run, both_ok, res, wrap]
    all_goals rw [← e]


private theorem slow_outer (xs : List Word) (small : xs.length < 2^32)
    (f fuel i : Nat) (acc : Word) (range : i ≤ xs.length)
    (aligned : (xs.length-i) % 4 = 0) (enough : xs.length-i < fuel)
    (nested : xs.length < f) :
    iterate (fn0_2_turn1 ref f xs) fuel (i,acc) =
      some (xs.length, acc + BitVec.ofNat 64 (count (xs.drop i))) := by
  apply batches_run xs 4 _ _ _ fuel i acc range aligned enough
  · intro t
    simp [fn0_2_turn1]
  · intro i acc pos aligned
    let n := if xs.length - i > 124 then 124 else xs.length - i
    have bounds : 0 < n ∧ n ≤ 124 ∧ n ≤ xs.length-i ∧ n % 4 = 0 := by
      unfold n
      split <;> omega
    let part := (xs.drop i).take n
    have valid : n ≤ (xs.drop i).length := by rw [List.length_drop]; omega
    have len : part.length = n := by simp [part, Nat.min_eq_left bounds.2.2.1]
    obtain ⟨a,b,c,d,run,res⟩ := slow_inner part (by omega) f f 0 0 0 0 0 part
      (by simp) (by simp) (by omega) (by omega) clear clear clear clear
    rw [show total 0 0 0 0 = 0 by rfl, Nat.zero_add] at res
    refine ⟨n,by omega,by omega,by omega,?_⟩
    have range : i ≤ xs.length := by omega
    have wrap : (i+n) % 2^32 = i+n := Nat.mod_eq_of_lt (by omega)
    have get : first (xs.drop i) n = some part := ite_eq_left valid
    by_cases big : xs.length - i > 124
    all_goals
      first
      | have e : n = 124 := ite_eq_left big
        rw [e] at get wrap
      | have e : n = xs.length - i := ite_eq_right big
        rw [e] at get wrap
    all_goals
      simp only [fn0_2_turn1, decide_eq_true_eq, pos, requireTrue, range, minus, suffix,
        ite_true, ite_false, big, Option.bind_eq_bind, Option.bind_some, Option.pure_def, get,
        run, finish_step, wrap, BitVec.add_assoc, ← BitVec.ofNat_add]
    all_goals unfold total at res; rw [res, ← e]


private theorem single (x : Word) : byteTotal (byteAdd 0 (bytePop x)) 8 = ones 64 x := by
  rw [(combine _ _ 0 8 clear (pop x).1 (by decide)).2, (pop x).2]
  exact Nat.zero_add _

private theorem tail_ok (xs : List Word) (h : xs.length = 4) (f : Nat) :
    ∃ a b c d, fn0_0 ref f 0 0 0 0 xs = some (a,b,c,d) ∧ total a b c d = count xs := by
  obtain _ | ⟨a,xs⟩ := xs
  · simp at h
  obtain _ | ⟨b,xs⟩ := xs
  · simp at h
  obtain _ | ⟨c,xs⟩ := xs
  · simp at h
  obtain _ | ⟨d,xs⟩ := xs
  · simp at h
  simp at h
  subst xs
  refine ⟨_,_,_,_,split_ok f a b c d,?_⟩
  simp only [total, single, count, List.map_cons, List.sum_cons, Nat.add_assoc]
  simp

theorem paired_result (xs : List Word) (small : xs.length < 2^32)
    (rows : xs.length % 4 = 0) :
    entry0 (applyBlock machine) (xs.length+1) xs = some (BitVec.ofNat 64 (count xs)) := by
  rw [entry0_equivalent]
  change entry0 ref _ _ = _
  let n := xs.length - xs.length % 8
  let pre := xs.take n
  have le : n ≤ xs.length := by unfold n; omega
  have len : pre.length = n := by simp [pre, Nat.min_eq_left le]
  have aligned : n % 8 = 0 := by unfold n; omega
  have part := outer pre (by omega) (xs.length+1) (xs.length+1) 0 0
     (by omega) (by omega) (by omega) (by omega)
  simp only [List.drop_zero] at part
  have get : first xs (xs.length - xs.length % 8) = some pre := ite_eq_left le
  have endLen : (xs.drop n).length = xs.length % 8 := by
    rw [List.length_drop]
    unfold n
    omega
  have cut : suffix xs n = some (xs.drop n) := ite_eq_left le
  have join : count pre + count (xs.drop n) = count xs := partition_count xs n
  have sub : minus xs.length (xs.length % 8) = some (xs.length - xs.length % 8) :=
    ite_eq_left (by omega)
  -- Peel forwarding calls and re-establish their guards without naming
  -- the wrappers. The same script works after another module is inserted.
  repeat
    fail_if_success change fn0_9 ref (xs.length+1) xs = _
    conv => lhs; whnf
    simp only [requireTrue, modulo, decide_eq_true_eq, small, rows,
      ite_true, show (4:Nat) ≠ 0 by decide, ite_false, Option.bind_eq_bind,
      Option.bind_some]
  simp only [fn0_9, requireTrue, modulo, decide_eq_true_eq, small, rows,
    ite_true, show (4:Nat) ≠ 0 by decide, show (8:Nat) ≠ 0 by decide, ite_false,
    Option.bind_eq_bind, Option.bind_some, Option.pure_def, sub, get, part]
  by_cases odd : xs.length % 8 = 4
  · obtain ⟨a,b,c,d,run,res⟩ := tail_ok (xs.drop n) (by omega) (xs.length+1)
    simp only [odd, ite_true, len, cut, run, both_ok, res, Option.bind_some]
    simp [← BitVec.ofNat_add, join]
  · have empty : xs.drop n = [] := List.length_eq_zero_iff.mp (by omega)
    rw [empty, show count [] = 0 by rfl, Nat.add_zero] at join
    simp [odd,join]

theorem delayed_result (xs : List Word) (small : xs.length < 2^32)
    (rows : xs.length % 4 = 0) :
    entry2 (applyBlock machine) (xs.length+1) xs = some (BitVec.ofNat 64 (count xs)) := by
  rw [entry2_equivalent]
  change entry2 ref _ _ = _
  have run := slow_outer xs small (xs.length+1) (xs.length+1) 0 0
     (by omega) (by omega) (by omega) (by omega)
  repeat
    fail_if_success change fn0_2 ref (xs.length+1) xs = _
    conv => lhs; whnf
    simp only [requireTrue, modulo, decide_eq_true_eq, small, rows,
      ite_true, show (4:Nat) ≠ 0 by decide, ite_false, Option.bind_eq_bind,
      Option.bind_some]
  simp only [fn0_2, requireTrue, modulo, decide_eq_true_eq, small, rows,
    ite_true, show (4:Nat) ≠ 0 by decide, ite_false, Option.bind_eq_bind,
    Option.bind_some, Option.pure_def, run]
  simp

-- State both answers as unbounded numbers. A modulo-2^64 match alone
-- would be weaker than the register-set cardinality specification.
theorem exact_counts (xs : List Word) (small : xs.length < 2^32)
    (rows : xs.length % 4 = 0) :
    (entry0 (applyBlock machine) (xs.length+1) xs).map BitVec.toNat =
      some (xs.map (ones 64)).sum ∧
    (entry2 (applyBlock machine) (xs.length+1) xs).map BitVec.toNat =
      some (xs.map (ones 64)).sum := by
  rw [paired_result xs small rows, delayed_result xs small rows]
  simp only [Option.map_some, count, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (fits xs small)]
  exact ⟨trivial,trivial⟩

#print axioms exact_counts
#print axioms delayed_result
#print axioms paired_result
#print axioms checksum_result
end Laser.Machine.Caller
