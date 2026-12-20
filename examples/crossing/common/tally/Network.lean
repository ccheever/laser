-- @ref LLP 0049.017.014#chunk-contracts
import Splice

-- Reuse the existing validation proofs with continuous scalar and
-- vector execution. Each field is checked on the same linked image.
namespace Network
open Mixed Route Lap Rows Walking Splice

structure Checked (a : Image) : Prop where
  saved : (List.range 8).all (fun i => untouched a.words (8+i))
  capacity : a.pc 184 < 2^64
  installed : linked (code a) (a.pc 81) (Mapped.site a).fast.groups.words
  length : (Mapped.site a).fast.groups.words.length = 82
  split : follows a 0 4 (Mapped.site a).enter
  begin : follows a 8 3 (Mapped.site a).tiny.start
  small : follows a 11 6 (Mapped.site a).tiny.body
  probe : follows a 20 10 (Mapped.site a).probe
  start : follows a 62 8 (Mapped.site a).fast.groups.start
  head : follows a 76 5 (Mapped.site a).fast.groups.head
  check : follows a 163 6 (Mapped.site a).fast.groups.check
  back : follows a 70 6 (Mapped.site a).fast.groups.back
  suffix : follows a 30 5 (Mapped.site a).fast.rest.setup
  lap : follows a 35 11 (Mapped.site a).fast.rest.body
  retry : follows a 169 1 (Mapped.site a).fast.retry.init
  scan : follows a 170 6 (Mapped.site a).fast.retry.step
  badWidth : returns a 2 4
  good : returns a 17 3
  bounds : returns a 46 4
  zero : returns a 50 4
  short : returns a 54 3
  one : returns a 57 5
  found : returns a 177 4
  late : returns a 181 3

variable {a : Image} {r t u : Regs} {m : Memory} {out : Slot.Output}
  {i j : Nat} {v : Lanes.Values} {live : Nat → Lanes.Values}

theorem fits (h : Checked a) {i : Nat} (le : i ≤ 184) : a.pc i < 2^64 := by
  have top := h.capacity
  unfold Image.pc at *
  omega

theorem closed (rules : Producer.Checked (Mapped.site a)) {f}
    (ran : Lanes.run 16 (Mapped.site a).fast.groups.words {} = some f)
    (written : Lanes.writes f = [16,17]) : Closed f := by
  have ok := rules.block.group.lanes
  simp only [Lanes.accepts,Envelope.wants,ran,Bool.and_eq_true,List.all_eq_true,
    beq_iff_eq] at ok
  have proof := ok.2
  intro i hi
  by_cases absent : f.x i = none
  · exact .inl absent
  have changes : i ∈ Lanes.writes f := by simp [Lanes.writes,hi,Option.isSome_iff_ne_none,absent]
  rw [written] at changes
  simp only [List.mem_cons,List.not_mem_nil,or_false] at changes
  right
  rcases changes with rfl|rfl
  · exact ⟨.upper,_,proof (16,.upper,Lanes.span 128 128) (by simp),
      fun j h => ((Lanes.span_mem _ _ _).mp h).1⟩
  exact ⟨.lower,_,proof (17,.lower,Lanes.span 128 128) (by simp),
    fun j h => ((Lanes.span_mem _ _ _).mp h).1⟩

theorem visit (h : Checked a) (rules : Producer.Checked (Mapped.site a)) (le : j ≤ 184)
    (go : Batch.Visit (Mapped.site a).fast.groups m v r t (a.pc j)) :
    (t 0 = r 0 ∧ t 2 = r 2) ∧
    (Runs a (a.pc j) t m (r 0) (low (r 2)) out →
      Runs a (a.pc 76) r m (r 0) (low (r 2)) out) := by
  obtain ⟨go,⟨f,chain,_,_,written,inside,_,compare⟩⟩ := go
  constructor
  · rw [rules.block.group.compare] at compare
    have eq := (Outcome.done.inj (Option.some.inj compare)).1
    subst t
    have saved (i : Nat) (bound : i < 16) :
        (VectorStep.realize m (Batch.prepared r 16) (Batch.prepared r) v f).gpr i =
          Batch.prepared r i :=
      Envelope.retained (by omega) (by rw [written];simp;omega)
    exact ⟨saved 0 (by decide),saved 2 (by decide)⟩
  intro tail
  refine pureStep h.head (j:=81) (fits h (by decide)) go ?_
  have pc : a.pc 81+4*(Mapped.site a).fast.groups.words.length = a.pc 163 := by
    rw [h.length];unfold Image.pc;omega
  have sub : ∀ w ∈ (Mapped.site a).fast.groups.words, w ∈ a.words :=
    fun w hw => List.mem_of_mem_drop (List.mem_of_mem_take hw)
  exact vector (v:=v) h.installed sub pc chain (closed rules chain written) inside
    (pureStep h.check (fits h le) compare tail)

theorem groups (h : Checked a) (ok : Producer.Checked (Mapped.site a))
    {pc : Nat} (path : Batch.Path (Mapped.site a).fast.groups m live i r j t pc) :
    (t 0 = r 0 ∧ t 2 = r 2) ∧
    (Runs a pc t m (r 0) (low (r 2)) out → Runs a (a.pc 76) r m (r 0) (low (r 2)) out) := by
  induction path with
  | retry go => exact visit h ok (j:=169) (by decide) go
  | last go exit =>
    obtain ⟨keep,run⟩ := visit (out:=out) h ok (j:=70) (by decide) go
    exact ⟨keep,fun tail => run (pureStep h.back (j:=30) (fits h (by decide)) exit tail)⟩
  | @next i r t j dst pc go more _ ih =>
    obtain ⟨⟨base,count⟩,run⟩ := visit (out:=out) h ok (j:=70) (by decide) go
    have eq₀ : Batch.advance t 0 = r 0 := base
    have eq₂ : Batch.advance t 2 = r 2 := count
    rw [eq₀,eq₂] at ih
    exact ⟨ih.1,fun tail => run (pureStep h.back (j:=76) (fits h (by decide)) more (ih.2 tail))⟩

theorem remainder (h : Checked a) (ok : Producer.Checked (Mapped.site a))
    (go : Remainder.Path (Mapped.site a).fast.rest m r t (a.pc j))
    (le : j ≤ 184) (tail : Runs a (a.pc j) t m (r 0) (low (r 2)) out) :
    Runs a (a.pc 35) r m (r 0) (low (r 2)) out := by
  generalize eq : a.pc j = pc at go
  induction go with
  | @stop r t pc safe step =>
    rw [←eq] at step
    exact prepend (reads:=[r 0+r 12*4]) h.lap (fits h le) step (by simpa) tail
  | @next r t u pc safe step _ ih =>
    apply prepend (reads:=[r 0+r 12*4]) h.lap (j:=35) (fits h (by decide)) step (by simpa)
    have keep : t 0 = r 0 ∧ t 2 = r 2 := by
      rw [ok.block.suffix.step,Remainder.lap] at step
      split at step
      · split at step <;> obtain ⟨e,_⟩ := Outcome.done.inj (Option.some.inj step) <;>
          subst t <;> exact ⟨rfl,rfl⟩
      obtain ⟨e,_⟩ := Outcome.done.inj (Option.some.inj step)
      subst t
      exact ⟨rfl,rfl⟩
    rw [keep.1,keep.2] at ih
    exact ih tail eq

theorem rest (h : Checked a) (ok : Producer.Checked (Mapped.site a))
    (go : Remainder.Trace (Mapped.site a).fast.rest m r t (a.pc j))
    (le : j ≤ 184) (tail : Runs a (a.pc j) t m (r 0) (low (r 2)) out) :
    Runs a (a.pc 30) r m (r 0) (low (r 2)) out := by
  rcases go with ⟨direct,rfl,eq⟩|⟨begin,path⟩
  · rw [eq] at tail
    exact pureStep h.suffix (j:=46) (fits h (by decide)) direct tail
  exact pureStep h.suffix (j:=35) (fits h (by decide)) begin (remainder h ok path le tail)

theorem retry (h : Checked a) {base count : Word}
    (path : Search.Hits (Mapped.site a).fast.retry m base count r t)
    (tail : Runs a (a.pc 177) t m base count out) :
    Runs a (a.pc 170) r m base count out := by
  induction path with
  | @last r t safe step =>
    exact prepend (reads:=[r 15+r 16*4]) h.scan (j:=177) (fits h (by decide)) step (by simpa) tail
  | @next r t u safe step _ ih =>
    exact prepend (reads:=[r 15+r 16*4]) h.scan (j:=170) (fits h (by decide)) step (by simpa) (ih tail)

theorem wide (h : Checked a) (ok : Producer.Checked (Mapped.site a))
    (go : Producer.Wide (Mapped.site a).fast m live r t (a.pc j))
    (le : j ≤ 184) (tail : Runs a (a.pc j) t m (r 0) (low (r 2)) out) :
    Runs a (a.pc 62) r m (r 0) (low (r 2)) out := by
  generalize eq : a.pc j = pc at go
  cases go with
  | suffix enter path endAt =>
    rename_i u
    obtain ⟨⟨ptr,count⟩,run⟩ := groups (out:=out) h ok path
    apply pureStep h.start (j:=76) (fits h (by decide)) enter
    apply run
    rw [←eq] at endAt
    have p : u 0 = r 0 := ptr
    have n : u 2 = r 2 := count
    rw [←p,←n] at tail
    change Runs a (a.pc 30) u m (r 0) (low (r 2)) out
    rw [←p,←n]
    exact rest h ok endAt le tail
  | reject enter path setup endAt =>
    rw [eq] at tail
    exact pureStep h.start (j:=76) (fits h (by decide)) enter
      ((groups h ok path).2 (pureStep h.retry (j:=170) (fits h (by decide)) setup (retry h endAt tail)))

theorem tiny (h : Checked a) {b n : Word}
    (path : Short.Path (Mapped.site a).tiny m b n r t (a.pc j))
    (le : j ≤ 184) (tail : Runs a (a.pc j) t m b n out) :
    Runs a (a.pc 11) r m b n out := by
  generalize eq : a.pc j = pc at path
  induction path with
  | @last r _ _ safe step =>
    rw [←eq] at step
    exact prepend (reads:=[r 0+0]) h.small (fits h le) step (by simpa using safe) tail
  | @next r _ _ _ safe step _ ih =>
    exact prepend (reads:=[r 0+0]) h.small (j:=11) (fits h (by decide)) step (by simpa using safe) (ih tail eq)

theorem short (h : Checked a)
    (trace : Short.Trace (Mapped.site a).tiny m r t (a.pc j)) (le : j ≤ 184)
    (tail : Runs a (a.pc j) t m (r 0) (low (r 2)) out) :
    Runs a (a.pc 8) r m (r 0) (low (r 2)) out := by
  rcases trace with ⟨direct,rfl,eq⟩|⟨start,path⟩
  · rw [eq] at tail
    exact pureStep h.begin (j:=17) (fits h (by decide)) direct tail
  exact pureStep h.begin (j:=11) (fits h (by decide)) start (tiny h path le tail)

theorem both (h : Checked a) (le : j ≤ 184) (safe : Producer.Leading r)
    (go : (Mapped.site a).probe (Producer.split r) m =
      Search.edge (a.pc j) t ⟨m,[.read (r 0+4),.read (r 0+0)]⟩)
    (tail : Runs a (a.pc j) t m (r 0) (low (r 2)) out) :
    Runs a (a.pc 20) (Producer.split r) m (r 0) (low (r 2)) out :=
  prepend (reads:=[r 0+4,r 0+0]) h.probe (fits h le) go
    (by simpa using And.intro safe.2 safe.1) tail

theorem accepted (h : Checked a) (ok : Producer.Checked (Mapped.site a))
    (hit : Producer.Accepted (Mapped.site a) r m live t)
    (sent : (if 63 < low (r 2) then Mapped.writer a 46 4 t m else Mapped.writer a 17 3 t m)
      = some out) :
    Runs a a.base r m (r 0) (low (r 2)) out := by
  rcases hit with ⟨bound,⟨enter,trace⟩,_⟩|⟨large,⟨enter,safe,body⟩,_⟩
  · rw [ite_eq_right (BitVec.not_lt.mpr bound)] at sent
    exact pureStep h.split (j:=8) (fits h (by decide)) enter
      (short h (j:=17) trace (by decide) (finish h.good sent))
  rw [ite_eq_left large] at sent
  apply pureStep h.split (j:=20) (fits h (by decide)) enter
  rcases body with ⟨checked,go⟩|⟨checked,go⟩
  · exact both h (j:=62) (by decide) safe checked
      (wide h ok (j:=46) go (by decide) (finish h.bounds sent))
  exact both h (j:=30) (by decide) safe checked
    (rest h ok (j:=46) go (by decide) (finish h.bounds sent))

theorem rejected (h : Checked a) (ok : Producer.Checked (Mapped.site a)) {kind}
    (miss : Producer.Rejected (Mapped.site a) r m live t kind)
    (sent : Mapped.reject a kind t m = some out) :
    Runs a a.base r m (r 0) (low (r 2)) out := by
  cases kind
  · exact pureStep h.split (j:=8) (fits h (by decide)) miss.1
      (short h (j:=54) miss.2 (by decide) (finish h.short sent))
  all_goals
    obtain ⟨⟨enter,safe⟩,go⟩ := miss
    apply pureStep h.split (j:=20) (fits h (by decide)) enter
  · exact prepend (reads:=[r 0+0]) h.probe (j:=50) (fits h (by decide)) go
      (by simpa using safe.1) (finish h.zero sent)
  · exact both h (j:=57) (by decide) safe go (finish h.one sent)
  · rcases go with ⟨checked,path⟩|⟨checked,path⟩
    · exact both h (j:=30) (by decide) safe checked
        (rest h ok (j:=181) path (by decide) (finish h.late sent))
    exact both h (j:=62) (by decide) safe checked
      (wide h ok (j:=181) path (by decide) (finish h.late sent))
  exact both h (j:=62) (by decide) safe go.1
    (wide h ok (j:=177) go.2 (by decide) (finish h.found sent))

end Network
