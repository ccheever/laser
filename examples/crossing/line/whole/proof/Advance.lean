-- @ref LLP 0049.019.004#carry-a-prefix-through-an-edit
import Batch
namespace Line.Edit
open Search (Input Ready putAt)
open Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

theorem signature : other0.name = [102,105,116] ∧
    other0.params = [.view 0,.edit 1,.scalar 2,.scalar 3] ∧ other0.wideResult = true := by
  exact ⟨rfl,rfl,rfl⟩

variable {i : Input} {b : Batch i} {s : Locals} {k : Nat}

-- Resume the actual generated loop with its bound already captured.
def loopAt (b : Batch i) (k : Nat) : List Stmt :=
  match other0.body.drop 4 with
  | .counted iv _ _ inv body :: rest => .progress iv k b.len inv body :: rest
  | _ => []

structure At (b : Batch i) (k : Nat) (s : Locals) : Prop where
  adv : s 0 = some (.view b.src b.len)
  line : s 1 = some (.edit i.base i.cap)
  limit : s 3 = some (.scalar b.limit)
  width : s 4 = some (.scalar (b.width k))
  count : s 6 = some (.scalar (i.n+k))

theorem exhausted (a : At b k s) (m) (endOfInput : ¬k < b.len) :
    run m 2 s (loopAt b k) = b.trace k 0 := by
  simp [loopAt,other0,run,tick,endOfInput,Expr.eval,Math.apply,checked64,
    a.count,a.width,Batch.trace,pack]

theorem full (a : At b k s) (m) (more : k < b.len) (stop : i.n+k ≥ i.cap) :
    run m 4 s (loopAt b k) = b.trace k 0 := by
  simp [loopAt,other0,run,tick,more,Expr.eval,Test.eval,Cmp.apply,Math.apply,checked64,
    a.line,a.count,a.width,stop,exitLoop,Batch.trace,pack]

variable {m : Memory}

theorem reject (a : At b k s) (h : b.loaded m) (more : k < b.len)
    (room : i.n+k < i.cap) (fits : b.width k < 4294967296)
    (too : b.limit < b.width (k+1)) :
    run m 7 s (loopAt b k) = b.trace k 0 := by
  obtain ⟨read,small⟩ := h k more
  rw [b.step] at too
  have add : b.width k + b.adv k < 18446744073709551616 := by omega
  simp [loopAt,other0,run,tick,more,Expr.eval,Test.eval,Cmp.apply,Math.apply,checked64,
    a.line,a.count,a.width,show ¬i.n+k ≥ i.cap by omega,exitLoop,Batch.trace,pack,
    a.adv,a.limit,load,read,show word (b.adv k) = _ from Nat.mod_eq_of_lt small,too,add]

theorem accept (a : At b k s) (h : b.loaded m) (more : k < b.len)
    (room : i.n+k < i.cap) (bound : i.cap ≤ 1048576)
    (ok : b.width (k+1) ≤ b.limit) (fuel : Nat) :
    ∃ t, At b (k+1) t ∧ run m (fuel+8) s (loopAt b k) =
      .wrote (i.ptr (i.n+k)) (b.width (k+1))
        (run (update m (i.ptr (i.n+k)) (b.width (k+1))) fuel t (loopAt b (k+1))) := by
  obtain ⟨read,small⟩ := h k more
  have := b.limit32
  rw [b.step] at ok
  have add : b.width k + b.adv k < 4294967296 := by omega
  let u := put (put (put s 7 (.scalar k)) 8 (.scalar (b.adv k))) 9 (.scalar (b.width (k+1)))
  let t := put (put u 4 (.scalar (b.width (k+1)))) 6 (.scalar (i.n+k+1))
  refine ⟨t,⟨a.adv,a.line,a.limit,rfl,rfl⟩,?_⟩
  simp [loopAt,other0,run,tick,more,Expr.eval,Test.eval,Cmp.apply,Math.apply,checked64,
    a.line,a.count,a.width,show ¬i.n+k ≥ i.cap by omega,room,checked,
    a.adv,a.limit,load,read,show word (b.adv k) = _ from Nat.mod_eq_of_lt small,
    show ¬b.width k+b.adv k > b.limit by omega,
    show b.width k+b.adv k < 18446744073709551616 by omega,
    show word (b.width k+b.adv k) = _ from Nat.mod_eq_of_lt add,
    add,show i.n+k+1 < 4294967296 by omega, Batch.step, Input.ptr, t,u]

theorem extend {s m code f g n} (e : run m f s code = .value n) (le : f ≤ g) :
    run m g s code = .value n := by
  rw [← Nat.add_sub_of_le le, stable (by rw [e]; rfl), e]

theorem stop (a : At b k s) (h : b.loaded m) (t : Nat) (remain : k+t = b.len)
    (space : i.n+k ≤ i.cap) (fits : b.width k < 4294967296)
    (why : b.len = k ∨ i.cap = i.n+k ∨ b.limit < b.width (k+1)) :
    run m (8*t+7) s (loopAt b k) = b.trace k 0 ∧
    (∀ j, k < j → j ≤ b.len → i.n+j ≤ i.cap → b.limit < b.width j) := by
  constructor
  · rw [Batch.trace]
    by_cases more : k < b.len
    · by_cases room : i.n+k < i.cap
      · exact extend (reject a h more room fits (by omega)) (by omega)
      · exact extend (full a m more (by omega)) (by omega)
    · exact extend (exhausted a m more) (by omega)
  · intro j hj left right
    exact Nat.lt_of_lt_of_le (show b.limit < b.width (k+1) by omega)
      (increasing b.stream (i.n+(k+1)) (i.n+j) (by omega))

theorem advance (v : Ready i) (h : b.loaded m) (a : At b k s)
    (space : i.n+k ≤ i.cap) (fits : b.width k < 4294967296)
    (ok : k = 0 ∨ b.width k ≤ b.limit) (t : Nat) (remain : k+t = b.len) :
    ∃ n, Best b (k+n) ∧ run m (8*t+7) s (loopAt b k) = b.trace k n := by
  induction t generalizing k m s with
  | zero =>
    obtain ⟨e,mx⟩ := stop a h 0 remain space fits (.inl remain.symm)
    exact ⟨0,⟨Nat.le_of_eq remain,space,fits,ok,mx⟩,e⟩
  | succ t ih =>
    by_cases go : i.n+k < i.cap ∧ b.width (k+1) ≤ b.limit
    · obtain ⟨u,atU,e⟩ := accept a h (by omega) go.1 v.ok.1 go.2 (8*t+7)
      obtain ⟨n,best,next⟩ := ih (b.keep h go.1 (b.width (k+1))) atU (by omega)
        (Nat.lt_of_le_of_lt go.2 b.limit32) (.inr go.2) (by omega)
      refine ⟨n+1,by rwa [show k+(n+1) = k+1+n by omega],?_⟩
      rw [show 8*(t+1)+7 = 8*t+7+8 by omega,e,next,Batch.trace]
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
  run i.env.read (8*b.len+14+extra) (initial r other0.params 0) other0.body

variable {r : Nat → Nat}

theorem invalid (args : Start b r) (bad : ¬ i.ok) (mem : Memory) (fuel : Nat) :
    run mem (fuel+2) (initial r other0.params 0) other0.body =
      .value 18446744073709551615 := by
  by_cases large : i.cap > 1048576
  · simp [run,other0,tick,Test.eval,Expr.eval,Cmp.apply,checked,checked64,initial,args.cap,large]
  · have too : i.n > i.cap := by unfold Search.Input.ok at bad; omega
    simp [run,other0,tick,Test.eval,Expr.eval,Cmp.apply,checked,checked64,initial,args.cap,
      args.used,large,too]

theorem finished (b : Batch i) (n k) : (b.trace k n).complete = true := by
  induction n generalizing k with
  | zero => rfl
  | succ n ih => exact ih (k+1)

theorem fit (args : Start b r) (v : Ready i) (loaded : b.loaded i.env.read) :
    ∃ n, Best b n ∧ ∀ extra, execute b r extra = b.trace 0 n := by
  let s := initial r other0.params 0
  have src : s 0 = some (.view b.src b.len) := by simp [s,initial,other0,args.src,args.len]
  have line : s 1 = some (.edit i.base i.cap) := by simp [s,initial,other0,args.line,args.cap]
  have used : s 2 = some (.scalar i.n) := by simp [s,initial,other0,args.used]
  have lim : s 3 = some (.scalar b.limit) := by simp [s,initial,other0,args.limit]
  have cap : ¬i.cap > 1048576 := Nat.not_lt.mpr v.ok.1
  have count : ¬i.n > i.cap := Nat.not_lt.mpr v.ok.2
  have w : b.width 0 = i.e i.n := b.old v (Nat.le_refl _)
  have enter : ∃ t f, At b 0 t ∧ f ≤ 7 ∧ ∀ g,
      run i.env.read (g+f) s other0.body =
      run i.env.read g t (loopAt b 0) := by
    by_cases empty : i.n = 0
    · have zero : b.width 0 = 0 := by simp [Batch.width,Batch.ends,empty,total]
      let t := put (put s 4 (.scalar 0)) 6 (.scalar i.n)
      refine ⟨t,5,⟨src,line,lim,by rw [zero]; rfl,rfl⟩,by decide,fun g => ?_⟩
      simp [other0,run,tick,Expr.eval,Test.eval,Cmp.apply,checked,checked64,cap,line,used,
        empty,loopAt,src,t]
    · have prev : i.n-1 < i.n := by omega
      have read := v.init _ prev
      rw [show i.n-1+1 = i.n by omega] at read
      let u := put (put s 4 (.scalar 0)) 5 (.scalar (i.e i.n))
      let t := put (put u 4 (.scalar (i.e i.n))) 6 (.scalar i.n)
      refine ⟨t,7,⟨src,line,lim,by rw [w]; rfl,rfl⟩,by decide,fun g => ?_⟩
      simp [other0,run,tick,Expr.eval,Test.eval,Cmp.apply,checked,checked64,cap,line,used,
        count,empty,loopAt,src,t,u,load,Math.apply,show 1 ≤ i.n by omega,
        show i.n-1 < i.cap by omega,read,show word (i.e i.n) = _ from Nat.mod_eq_of_lt v.fits]
  obtain ⟨t,f,atT,le,start⟩ := enter
  obtain ⟨n,best,eq⟩ := advance v loaded atT v.ok.2 (by rw [w]; exact v.fits)
    (.inl rfl) b.len (Nat.zero_add _)
  rw [Nat.zero_add] at best
  refine ⟨n,best,fun extra => ?_⟩
  unfold execute
  rw [show 8*b.len+14+extra = 8*b.len+7+f+(7-f+extra) by omega,
    stable (by rw [start,eq]; exact finished _ _ _),start,eq]
#print axioms fit
end Line.Edit
