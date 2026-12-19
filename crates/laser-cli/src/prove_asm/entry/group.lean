-- @ref LLP 0049.017.012.000#several-source-steps-per-visit
namespace Group

def sums (first : Nat) : List (Nat × List Nat) → List E
  | [] => []
  | (_,regs) :: rest =>
    let group := (List.range regs.length).map fun j => E.arg (first+j)
    let value := match group with
      | [] => E.lit 0
      | x :: xs => xs.foldl (E.calc .plus) x
    value :: sums (first+regs.length) rest

abbrev MapWords := List E

def projected (q : MapWords) (r : Inputs) := q.map (fun x => x.eval r emptyInputs)
def values (f : Frame) (a s : Inputs) := f.values.map (fun x => x.eval a s)

-- Every physical carry is read at the cut, never reconstructed
-- from the portable state. At reentry the future register split is free.
def fits (fs : Facts) (q : MapWords) (f : Frame) : Trip → Bool
  | .again i l vs _ => establish fs ⟨i,l,vs⟩ &&
    (same f.index i && same f.left l && sameList f.values (q.map (plug ⟨i,l,vs⟩ 0)))
  | _ => false

theorem no_samples (x : E) (h : earlier 0 x) (a s : Inputs) :
    x.eval a s = x.eval a emptyInputs := by
  induction x with
  | sample => exact nomatch h
  | «calc» op x y ih jh =>
    simp only [earlier, Bool.and_eq_true] at h
    rw [E.eval, E.eval, ih h.1, jh h.2]
  | choose t y z ht hy hz =>
    simp only [earlier, Bool.and_eq_true] at h
    rw [E.eval, E.eval, ht h.1.1, hy h.1.2, hz h.2]
  | clip x ih => exact ih h
  | _ => rfl

theorem fits_ok {fs : Facts} {q : MapWords} {f : Frame} {i l : E} {vs : List E}
    (valid : q.all (earlier 0)) (h : fits fs q f (.again i l vs)) (a s : Inputs) :
    Holds fs (slots (i.eval a s) (l.eval a s) (vs.map (fun v => v.eval a s))) ∧
    f.index.eval a s = i.eval a s ∧ f.left.eval a s = l.eval a s ∧
    values f a s = projected q (slots (i.eval a s) (l.eval a s) (vs.map (fun v => v.eval a s))) := by
  simp only [fits, Bool.and_eq_true] at h
  refine ⟨established h.1 a s, same_eval h.2.1.1 a s, same_eval h.2.1.2 a s, ?_⟩
  simp only [values, sameList_eval h.2.2 a s, List.map_map, Function.comp_def, plugged, projected]
  exact List.map_congr_left fun x hx => no_samples x (List.all_eq_true.mp valid x hx) _ _

def exit (p : Counted) (hi : Nat) (f : Frame) : Trip → Bool
  | .done st result [] => hi == 0 && same (.lit 0) st && earlier 0 p.result && same (plug f 0 p.result) result
  | _ => false

-- Only an actual test of the current count can partition the range.
-- Zero tests inside a nonempty interval belong to the source body.
abbrev Continue := Nat → Nat → Trip → Bool

def partition (f : Frame) (lo hi : Nat) (visit : Continue) : Trip → Bool
  | .span i k t => same f.index i && decide (k ≤ lo) && visit lo hi t
  | .less v k y z =>
    same f.left v && decide (lo < k ∧ k ≤ hi) && visit lo (k-1) y && visit k hi z
  | .test v y z => same f.left v && decide (lo = 0 ∧ 0 < hi) && visit lo 0 y && visit 1 hi z
  | _ => false

-- Each descent discharges a guard or consumes an entire source body.
-- The latter can have no events at all. The depth budget also covers
-- this case. Only the latter opens the option of a backedge.
-- @ref LLP 0049.017.012.000#independently-checked-labels
abbrev Edge := Bool → Nat → Nat → Frame → Trip → Bool

def repeatEdge (fs : Facts) (q : MapWords) : Edge := fun used _ _ f t =>
  used && fits fs q f t

def visits (accept : Edge) (p : Counted) : Nat → Bool → Nat → Nat → Check
  | 0, _, _, _, _, _, _ => false
  | d+1, used, lo, hi, f, b, t =>
    f.ready b && (accept used lo hi f t ||
      partition f lo hi (fun l h r => visits accept p d used l h f b r) t ||
      (decide (0 < lo) && one f b (visits accept p d true (lo-1) (hi-1)) p.body 0 t))

def returning (accept : Edge) (p : Counted) : Edge := fun used lo hi f t =>
  accept used lo hi f t || exit p hi f t

def check (accept : Edge) (p : Counted) := visits (returning accept p) p

def header (q : MapWords) : Frame := ⟨.arg 0, .arg 1, q⟩

def validates (fs : Facts) (p : Counted) (c : Cycle) (l : Nat) (q : MapWords) : Bool :=
  c.enter.zeros && c.header.zeros && q.all (earlier 0) &&
    fits fs q ⟨.lit 0, .arg l, p.initial⟩ c.enter &&
    check (repeatEdge fs q) p 256 false 0 (2^32-1) (header q) 0 (specialize fs c.header)

end Group

namespace Group

theorem partition_ok {f : Frame} {n lo hi : Nat} {t : Trip} {visit : Continue}
    (ok : partition f lo hi visit t) (a s : Inputs) (len b : Nat) (m : Cells) (k : Next)
    (x : Option Answer) (count : (f.left.eval a s).toNat = n)
    (min : lo ≤ n) (max : n ≤ hi) (balance : (f.index.eval a s).toNat + n = len)
    (go : ∀ l h r, visit l h r → l ≤ n → n ≤ h →
      Together len x (r.run (wordsAt a) len k m s b)) :
    Together len x (t.run (wordsAt a) len k m s b) := by
  cases t <;> simp only [partition, Bool.and_eq_true, decide_eq_true_eq, Bool.false_eq_true] at ok
  · rw [Trip.run]
    unfold wordsAt
    rw [← same_eval ok.1.1 a s, ite_eq_left (span_iff.mpr (by omega))]
    exact go _ _ _ ok.2 min max
  · rw [Trip.run]
    rw [same_eval ok.1.1.1 a s] at count
    unfold wordsAt
    split
    · rename_i h
      rw [h] at count
      change 0 = n at count
      exact go _ _ _ ok.1.2 min (by omega)
    · rename_i h
      have nz := mt BitVec.toNat_inj.mp h
      exact go _ _ _ ok.2 (by change _ ≠ 0 at nz; omega) max
  · rw [Trip.run]
    rw [same_eval ok.1.1.1 a s] at count
    unfold wordsAt
    rw [count]
    split
    · exact go _ _ _ ok.1.2 min (by omega)
    · exact go _ _ _ ok.2 (by omega) max

def EdgeWith (finish : Finish) (accept : Edge) (p : Counted) (len total : Nat)
    (a : Inputs) (next : Next) : Prop :=
  ∀ used lo hi f b t, accept used lo hi f t →
    ∀ i n, i+n = len → lo ≤ n → n ≤ hi → n ≤ total → ((used → n < total) ∧ (used = false → n = total)) →
    ∀ s m, f.index.eval a s = BitVec.ofNat 32 i → f.left.eval a s = BitVec.ofNat 32 n →
    Together len (p.foldWith finish len n i (values f a s) m) (t.run (wordsAt a) len next m s b)

theorem verified (finish : Finish) (accept : Edge) (p : Counted) (len total : Nat)
    (a : Inputs) (next : Next) (small : len < 2^32)
    (back : EdgeWith finish accept p len total a next)
    (d : Nat) (used : Bool) (lo hi : Nat) (f : Frame) (b : Nat) (t : Trip)
    (ok : visits accept p d used lo hi f b t)
    (i n : Nat) (balance : i+n = len) (min : lo ≤ n) (max : n ≤ hi)
    (rank : n ≤ total) (spent : (used → n < total) ∧ (used = false → n = total))
    (s : Inputs) (fresh : Fresh s b) (m : Cells)
    (ix : f.index.eval a s = BitVec.ofNat 32 i)
    (rem : f.left.eval a s = BitVec.ofNat 32 n) :
    Together len (p.foldWith finish len n i (values f a s) m) (t.run (wordsAt a) len next m s b) := by
  induction d generalizing used lo hi f b t i n s m with
  | zero => exact nomatch ok
  | succ d ih =>
    have count : (f.left.eval a s).toNat = n := by
      rw [rem, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega)]
    simp only [visits, Bool.and_eq_true, Bool.or_eq_true, decide_eq_true_eq] at ok
    obtain ⟨ready, (edge | branch) | step⟩ := ok
    · exact back used lo hi f b t edge i n balance min max rank spent s m ix rem
    · have atIndex : (f.index.eval a s).toNat = i := by
        rw [ix, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega)]
      apply partition_ok branch a s len b m next _ count min max (by omega)
      intro l h r v mi ma
      exact ih used l h f b r v i n balance mi ma rank spent s fresh m ix rem
    · obtain ⟨pos,body⟩ := step
      cases n with
      | zero => omega
      | succ n =>
        have live : (f.args a s 0).toNat < len := by
          change (f.index.eval a s).toNat < len
          rw [ix, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega)]
          omega
        have arg : slots (.ofNat 32 i) (.ofNat 32 (n+1)) (values f a s) = f.args a s := by
          unfold Frame.args values
          rw [ix, rem]
        have sh : shift b s = emptyInputs := by
          funext j
          exact fresh _ (by omega)
        rw [Counted.foldWith]
        rw [arg]
        have cont : ∀ vs j r mem samples,
            visits accept p d true (lo-1) (hi-1) (f.next b vs) (b+j) r → Fresh samples (b+j) →
            f.args a samples = f.args a s →
            Together len
              (p.foldWith finish len n (i+1) (vs.map fun e => e.eval (f.args a samples) (shift b samples)) mem)
              (r.run (wordsAt a) len next mem samples (b+j)) := by
          intro vs j r mem samples h hf steady
          have hx : f.index.eval a samples = BitVec.ofNat 32 i :=
            (congrFun steady 0).trans ix
          have hl : f.left.eval a samples = BitVec.ofNat 32 (n+1) :=
            (congrFun steady 1).trans rem
          have x : (f.next b vs).index.eval a samples = BitVec.ofNat 32 (i+1) := by
            simp only [Frame.next, Sums.simplified]
            change f.index.eval a samples + 1 = _
            rw [hx, BitVec.ofNat_add]
            rfl
          have l : (f.next b vs).left.eval a samples = BitVec.ofNat 32 n := by
            change f.left.eval a samples - 1 = _
            rw [hl, BitVec.ofNat_add]
            exact BitVec.add_sub_cancel _ _
          have o := ih true _ _ _ _ _ h (i+1) n (by omega) (by omega) (by omega)
            (by omega) (by simp; omega) _ hf mem x l
          simp only [values, Frame.next, List.map_map, Function.comp_def, plugged] at o
          exact o
        have oneStep := one_ok f b _ ready a (f.args a s) len
          (fun _ _ _ => p.foldWith finish len n (i+1)) next cont p.body 0 t m s body fresh live rfl
        rw [sh] at oneStep
        exact oneStep

def EdgeOK (accept : Edge) (p : Counted) (len total : Nat)
    (a : Inputs) (next : Next) : Prop :=
  ∀ used lo hi f b t, accept used lo hi f t →
    ∀ i n, i+n = len → lo ≤ n → n ≤ hi → n ≤ total → (used → n < total) →
    ∀ s m, f.index.eval a s = BitVec.ofNat 32 i → f.left.eval a s = BitVec.ofNat 32 n →
    Together len (p.fold len n i (values f a s) m) (t.run (wordsAt a) len next m s b)

theorem checked_run (accept : Edge) (p : Counted) (len total : Nat)
    (a : Inputs) (next : Next) (small : len < 2^32)
    (back : EdgeOK accept p len total a next)
    (d : Nat) (used : Bool) (lo hi : Nat) (f : Frame) (b : Nat) (t : Trip)
    (ok : check accept p d used lo hi f b t)
    (i n : Nat) (balance : i+n = len) (min : lo ≤ n) (max : n ≤ hi)
    (rank : n ≤ total) (spent : (used → n < total) ∧ (used = false → n = total))
    (s : Inputs) (fresh : Fresh s b) (m : Cells)
    (ix : f.index.eval a s = BitVec.ofNat 32 i)
    (rem : f.left.eval a s = BitVec.ofNat 32 n) :
    Together len (p.fold len n i (values f a s) m) (t.run (wordsAt a) len next m s b) := by
  refine verified p.answer (returning accept p) p len total a next small ?_ _ _ _ _ _ _ _ ok
    i n balance min max rank spent s fresh m ix rem
  intro used lo hi f b t edge i n balance min max rank spent s m ix rem
  rcases Bool.or_eq_true_iff.mp edge with yes | finish
  · exact back used lo hi f b t yes i n balance min max rank spent.1 s m ix rem
  · cases t <;> try contradiction
    rename_i status resultWord more
    cases more <;> simp only [exit, Bool.and_eq_true, beq_iff_eq, Bool.false_eq_true] at finish
    have z : n = 0 := by omega
    subst n
    have sh : shift 0 s = s := by funext j; simp [shift]
    have arg : f.args a s = slots (.ofNat 32 i) 0 (values f a s) := by
      unfold Frame.args values
      rw [ix, rem]
      rfl
    have result := match_value finish.2 a s
    rw [sh, arg] at result
    rw [Counted.foldWith, Counted.answer, Trip.run, ← result]
    unfold wordsAt
    rw [← same_eval finish.1.1.2 a s, no_samples p.result finish.1.2 _ s]
    exact ⟨_,rfl,rfl,rfl,by simp⟩

end Group

-- Every reentry has consumed at least one source step, even when a
-- branch chose a shorter group. There may be fuel left over at exit.
namespace Group

theorem walk_ok (fs : Facts) (p : Counted) (c : Cycle) (q : MapWords) (len : Nat)
    (small : len < 2^32) (valid : q.all (earlier 0))
    (ok : check (repeatEdge fs q) p 256 false 0 (2^32-1) (header q) 0 (specialize fs c.header))
    (high : Nat → Inputs) (fuel i n : Nat) (xs : List Word) (m : Cells)
    (bound : n < fuel) (balance : i+n = len)
    (facts : Holds fs (slots (.ofNat 32 i) (.ofNat 32 n) xs)) :
    Together len (p.fold len n i (projected q (slots (.ofNat 32 i) (.ofNat 32 n) xs)) m)
      (c.walk len high fuel 0 (.ofNat 32 i) (.ofNat 32 n) xs m) := by
  induction fuel generalizing i n xs m with
  | zero => omega
  | succ fuel ih =>
    rw [Cycle.walk]
    dsimp only
    rw [Trip.transport _ _ _ (machineValue _), low_widen,
      ← Trip.transport _ _ _ (wordValue _), ← specialize_run facts]
    refine checked_run _ p len n _ _ small ?_ _ _ _ _ _ _ _ ok i n balance
      (Nat.zero_le _) (by omega) (Nat.le_refl _) (by simp) emptyInputs (fun _ _ => rfl) m rfl rfl
    intro used lo hi f b t edge j r eq _ _ _ spent s mem ix rem
    obtain ⟨did, fit⟩ := Bool.and_eq_true_iff.mp edge
    cases t <;> simp only [fits, Bool.false_eq_true] at fit
    obtain ⟨holds, ex, el, es⟩ := fits_ok valid fit _ s
    rw [← ex, ← el, ix, rem] at es holds
    rw [Trip.run, es]
    unfold wordsAt
    rw [← ex, ← el, ix, rem]
    have lt := spent did
    have retry := ih j r _ mem (by omega) eq holds
    cases fuel <;> exact retry

theorem allLengths (fs : Facts) (p : Counted) (c : Cycle) (l : Nat) (q : MapWords)
    (ok : validates fs p c l q) (r : Wide) (high : Nat → Inputs) (m : Cells) :
    c.enter.fullStatus ∧ c.header.fullStatus ∧
      Together (low r l).toNat (p.run l (low r) m) (c.run l r high m) := by
  simp only [validates, Bool.and_eq_true] at ok
  obtain ⟨⟨⟨⟨e,h⟩, valid⟩, init⟩, test⟩ := ok
  refine ⟨c.enter.status e, c.header.status h, ?_⟩
  rw [Cycle.run, Trip.transport _ _ _ (machineValue _),
    ← Trip.transport _ _ _ (wordValue _), Counted.run]
  cases he : c.enter <;> simp only [he, fits, Bool.false_eq_true] at init
  rename_i x y phys dest
  obtain ⟨holds,ex,el,es⟩ := fits_ok (f := ⟨.lit 0,.arg l,p.initial⟩) (i := x) (l := y) (vs := phys) valid init (low r) emptyInputs
  rw [Trip.run]
  unfold wordsAt
  rw [← ex, ← el]
  rw [← ex, ← el] at es holds
  have body := walk_ok fs p c q _ (low r l).isLt valid test high _ 0 _ (phys.map (fun v => v.eval (low r) emptyInputs)) m
    (Nat.lt_succ_self _) (Nat.zero_add _) (by simpa [E.eval] using holds)
  rw [BitVec.ofNat_toNat, BitVec.setWidth_eq] at body
  simp only [E.eval] at es
  rw [← es] at body
  exact body

end Group
