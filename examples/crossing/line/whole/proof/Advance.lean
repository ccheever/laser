-- @ref LLP 0049.019.004#carry-a-prefix-through-an-edit
-- @ref LLP 0049.019.004#name-facts-in-the-source
import Batch
namespace Line.Edit
open Search (Input Ready)
open Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

def producer := companion "fit"
def anchor := producer.atLoop (.induction "i")
-- The shape guard falls through. Only the nonempty case reads
-- the previous end. Both paths execute the counted-loop header.
def pre (nonempty : Bool) := entrySteps producer anchor [false,nonempty] + 1
def entryBudget := max (pre false) (pre true)
def tailSteps := (bodyOf anchor).length
def stride := tailSteps + 1
def budget (len : Nat) := stride*len+tailSteps+entryBudget

theorem signature : producer.params = [.view (producer.slot "adv"),.edit (producer.slot "line"),
    .scalar (producer.slot "used"),.scalar (producer.slot "limit")] ∧ producer.wideResult = true := by
  exact ⟨rfl,rfl⟩

variable {i : Input} {b : Batch i} {s : Locals} {k : Nat}

def loopAt (b : Batch i) (k : Nat) := progress anchor k b.len

structure At (b : Batch i) (k : Nat) (s : Locals) : Prop where
  adv : s (producer.slot "adv") = some (.view b.src b.len)
  line : s (producer.slot "line") = some (.edit i.base i.cap)
  limit : s (producer.slot "limit") = some (.scalar b.limit)
  width : s (producer.slot "width") = some (.scalar (b.width k))
  count : s (producer.slot "count") = some (.scalar (i.n+k))

theorem exhausted (a : At b k s) (m) (endOfInput : ¬k < b.len) :
    run m tailSteps s (loopAt b k) = b.trace k 0 := by
  obtain ⟨_,_,_,width,count⟩ := a
  resolve_slots [width count]
  conv in tailSteps => cbv
  conv in loopAt _ _ => cbv
  simp [run,tick,endOfInput,Expr.eval,Math.apply,checked64,width,count,Batch.trace,pack]

theorem full (a : At b k s) (m) (more : k < b.len) (stop : i.n+k ≥ i.cap) :
    run m tailSteps s (loopAt b k) = b.trace k 0 := by
  obtain ⟨_,line,_,width,count⟩ := a
  resolve_slots [line width count]
  conv in tailSteps => cbv
  conv in loopAt _ _ => cbv
  simp [run,tick,more,Expr.eval,Test.eval,Cmp.apply,Math.apply,checked64,
    line,count,width,stop,exitLoop,Batch.trace,pack]

variable {m : Memory}

theorem reject (a : At b k s) (h : b.loaded m) (more : k < b.len)
    (room : i.n+k < i.cap) (fits : b.width k < 4294967296)
    (too : b.limit < b.width (k+1)) :
    run m tailSteps s (loopAt b k) = b.trace k 0 := by
  obtain ⟨read,small⟩ := h k more
  rw [b.step] at too
  have add : b.width k + b.adv k < 18446744073709551616 := by omega
  obtain ⟨adv,line,lim,width,count⟩ := a
  resolve_slots [adv line lim width count]
  conv in tailSteps => cbv
  conv in loopAt _ _ => cbv
  simp [run,tick,more,Expr.eval,Test.eval,Cmp.apply,Math.apply,checked64,
    line,count,width,show ¬i.n+k ≥ i.cap by omega,exitLoop,Batch.trace,pack,
    adv,lim,load,read,show word (b.adv k) = _ from Nat.mod_eq_of_lt small,too,add]

theorem accept (a : At b k s) (h : b.loaded m) (more : k < b.len)
    (room : i.n+k < i.cap) (bound : i.cap ≤ 1048576)
    (ok : b.width (k+1) ≤ b.limit) :
    ∃ t, walk m stride s (loopAt b k) =
      some ([(i.ptr (i.n+k),b.width (k+1))],t,loopAt b (k+1)) ∧ At b (k+1) t := by
  obtain ⟨read,small⟩ := h k more
  have := b.limit32
  rw [b.step] at ok
  have add : b.width k + b.adv k < 4294967296 := by omega
  obtain ⟨adv,line,lim,width,count⟩ := a
  resolve_slots [adv line lim width count]
  conv in stride => cbv
  conv in (occs := *) loopAt _ _ => cbv
  simp [walk,tick,more,Expr.eval,Test.eval,Cmp.apply,Math.apply,checked64,
    line,count,width,show ¬i.n+k ≥ i.cap by omega,room,checked,
    adv,lim,load,read,show word (b.adv k) = _ from Nat.mod_eq_of_lt small,
    show ¬b.width k+b.adv k > b.limit by omega,
    show b.width k+b.adv k < 18446744073709551616 by omega,
    show word (b.width k+b.adv k) = _ from Nat.mod_eq_of_lt add,
    add,show i.n+k+1 < 4294967296 by omega, Batch.step, Input.ptr]
  refine ⟨_,⟨rfl,rfl⟩,adv,line,lim,?_,rfl⟩
  rw [b.step]; rfl
theorem extend {s m code f g n} (e : run m f s code = .value n) (le : f ≤ g) :
    run m g s code = .value n := by
  rw [← Nat.add_sub_of_le le, stable (by rw [e]; rfl), e]

theorem stop (a : At b k s) (h : b.loaded m) (t : Nat) (remain : k+t = b.len)
    (space : i.n+k ≤ i.cap) (fits : b.width k < 4294967296)
    (why : b.len = k ∨ i.cap = i.n+k ∨ b.limit < b.width (k+1)) :
    run m (stride*t+tailSteps) s (loopAt b k) = b.trace k 0 ∧
    (∀ j, k < j → j ≤ b.len → i.n+j ≤ i.cap → b.limit < b.width j) := by
  constructor
  · by_cases more : k < b.len
    · by_cases room : i.n+k < i.cap
      · exact extend (reject a h more room fits (by omega)) (Nat.le_add_left _ _)
      · exact extend (full a m more (by omega)) (Nat.le_add_left _ _)
    · exact extend (exhausted a m more) (Nat.le_add_left _ _)
  · intro j hj left right
    exact Nat.lt_of_lt_of_le (show b.limit < b.width (k+1) by omega)
      (increasing b.stream (i.n+(k+1)) (i.n+j) (by omega))

theorem advance (v : Ready i) (h : b.loaded m) (a : At b k s)
    (space : i.n+k ≤ i.cap) (fits : b.width k < 4294967296)
    (ok : k = 0 ∨ b.width k ≤ b.limit) (t : Nat) (remain : k+t = b.len) :
    ∃ n, Best b (k+n) ∧ run m (stride*t+tailSteps) s (loopAt b k) = b.trace k n := by
  induction t generalizing k m s with
  | zero =>
    obtain ⟨e,mx⟩ := stop a h 0 remain space fits (.inl remain.symm)
    exact ⟨0,⟨Nat.le_of_eq remain,space,fits,ok,mx⟩,e⟩
  | succ t ih =>
    by_cases go : i.n+k < i.cap ∧ b.width (k+1) ≤ b.limit
    · obtain ⟨u,e,atU⟩ := accept a h (by omega) go.1 v.ok.1 go.2
      obtain ⟨n,best,next⟩ := ih (b.keep h go.1 (b.width (k+1))) atU (by omega)
        (Nat.lt_of_le_of_lt go.2 b.limit32) (.inr go.2) (by omega)
      refine ⟨n+1,by rwa [show k+(n+1) = k+1+n by omega],?_⟩
      rw [Nat.mul_succ,Nat.add_right_comm,transfer e,prependWrites,prependWrites,
        applyWrites,applyWrites,next,Batch.trace]
    · obtain ⟨e,mx⟩ := stop a h (t+1) remain space fits (by omega)
      exact ⟨0,⟨by omega,space,fits,ok,mx⟩,e⟩

-- The portable result is a value. We make no claim about a physical
-- producer return slot, nor about the producer's machine instructions.
structure Start (b : Batch i) (r : Nat → Nat) : Prop where
  src : r 0 = b.src
  len : word (r 1) = b.len
  line : r 2 = i.base
  cap : word (r 3) = i.cap
  used : word (r 4) = i.n
  limit : word (r 5) = b.limit

def execute (b : Batch i) (r : Nat → Nat) (extra := 0) :=
  run i.env.read (budget b.len+extra) (initial r producer.params 0) producer.body

variable {r : Nat → Nat}

theorem invalid (args : Start b r) (bad : ¬ i.ok) (mem : Memory) (fuel : Nat) :
    run mem (fuel+entryBudget) (initial r producer.params 0) producer.body =
      .value 18446744073709551615 := by
  conv in entryBudget => cbv
  conv in (occs := *) producer => cbv
  by_cases large : i.cap > 1048576
  · simp [run,tick,Test.eval,Expr.eval,Cmp.apply,checked,checked64,initial,args.cap,large]
  · have too : i.n > i.cap := by unfold Search.Input.ok at bad; omega
    simp [run,tick,Test.eval,Expr.eval,Cmp.apply,checked,checked64,initial,args.cap,
      args.used,large,too]

theorem finished (b : Batch i) (n k) : (b.trace k n).complete = true := by
  induction n generalizing k with
  | zero => rfl
  | succ n ih => exact ih (k+1)

theorem fit (args : Start b r) (v : Ready i) (loaded : b.loaded i.env.read) :
    ∃ n, Best b n ∧ ∀ extra, execute b r extra = b.trace 0 n := by
  let s := initial r producer.params 0
  have inputs : s (producer.slot "adv") = some (.view b.src b.len) ∧
      s (producer.slot "line") = some (.edit i.base i.cap) ∧
      s (producer.slot "used") = some (.scalar i.n) ∧
      s (producer.slot "limit") = some (.scalar b.limit) := by
    refine ⟨?_,?_,?_,?_⟩
    all_goals
      conv => lhs; arg 1; cbv
      unfold s
      conv in producer => cbv
      simp [initial,args.src,args.len,args.line,args.cap,args.used,args.limit]
  obtain ⟨src,line,used,lim⟩ := inputs
  resolve_slots [src line used lim]
  have cap : ¬i.cap > 1048576 := Nat.not_lt.mpr v.ok.1
  have count : ¬i.n > i.cap := Nat.not_lt.mpr v.ok.2
  have w : b.width 0 = i.e i.n := b.old v (Nat.le_refl _)
  have enter : ∃ f t, f ≤ entryBudget ∧
      walk i.env.read f s producer.body = some ([],t,loopAt b 0) ∧ At b 0 t := by
    by_cases empty : i.n = 0
    · have zero : b.width 0 = 0 := by simp [Batch.width,Batch.ends,empty,total]
      refine ⟨pre false,?_⟩
      conv in (occs := *) pre _ => cbv
      conv in entryBudget => cbv
      conv in producer => cbv
      conv in loopAt _ _ => cbv
      simp [walk,tick,Expr.eval,Test.eval,Cmp.apply,checked,checked64,cap,line,used,empty,src]
      exact ⟨src,line,lim,by rw [zero]; rfl,by rw [empty]; rfl⟩
    · have prev : i.n-1 < i.n := by omega
      have read := v.init _ prev
      rw [show i.n-1+1 = i.n by omega] at read
      refine ⟨pre true,?_⟩
      conv in (occs := *) pre _ => cbv
      conv in entryBudget => cbv
      conv in producer => cbv
      conv in loopAt _ _ => cbv
      simp [walk,tick,Expr.eval,Test.eval,Cmp.apply,checked,checked64,cap,line,used,
        count,empty,src,load,Math.apply,show 1 ≤ i.n by omega,
        show i.n-1 < i.cap by omega,read,show word (i.e i.n) = _ from Nat.mod_eq_of_lt v.fits]
      exact ⟨src,line,lim,by rw [w]; rfl,rfl⟩
  obtain ⟨f,t,le,start,atT⟩ := enter
  obtain ⟨n,best,eq⟩ := advance v loaded atT v.ok.2 (by rw [w]; exact v.fits)
    (.inl rfl) b.len (Nat.zero_add _)
  rw [Nat.zero_add] at best
  refine ⟨n,best,fun extra => ?_⟩
  have done := transfer start (stride*b.len+tailSteps)
  rw [prependWrites,applyWrites,eq] at done
  unfold execute budget
  rw [show stride*b.len+tailSteps+entryBudget+extra = stride*b.len+tailSteps+f+(entryBudget-f+extra) by omega,
    stable (by rw [done]; exact finished _ _ _),done]
#print axioms fit
end Line.Edit
