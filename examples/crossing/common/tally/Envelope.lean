-- @ref LLP 0049.017.014#carrying-a-vector-result
import Lanes
import Tail

namespace Envelope
open Route Lanes Lap
abbrev Words := Nat → Word

def addr (base : Word) (i : Nat) := base + BitVec.ofNat 64 i * 4
def data (m : Memory) (base : Word) (i : Nat) := low (m (addr base i))
def inputs (m : Memory) (base : Word) (v : Values) : Values :=
  fun i => if i < 128 then v i else m (addr base (i-128))

theorem plus (base : Word) (i j : Nat) : addr (addr base i) j = addr base (i+j) := by
  unfold addr
  rw [BitVec.ofNat_add,BitVec.add_mul,BitVec.add_assoc]

theorem natural {i : Nat} {n base : Word} (fit : Fits base n) (h : i < n.toNat) :
    Within base n (addr base i) := by
  have bound : i < 2^64 := Nat.lt_trans h n.isLt
  exact offset fit (show BitVec.ofNat 64 i < n by
    rw [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound]
    exact h)

-- The symbolic memory indices must also correspond to in-bounds,
-- non-wrapping, concrete four-byte accesses in the given allocation.
theorem accesses {mBase n : Word} {off width : Nat} {f : File}
    (order : addresses f = List.range width) (fit : Fits mBase n)
    (enough : off+width ≤ n.toNat) :
    ∀ i ∈ addresses f, Within mBase n (addr (addr mBase off) i) := by
  intro i mem
  rw [order,List.mem_range] at mem
  rw [plus]
  exact natural fit (by omega)

-- Exact endpoints are useful both for a safety assertion on success
-- and for showing that failure really does have a witness.
structure Part (values : Words) (off len : Nat) (lo hi : Word) : Prop where
  between : ∀ j, j < len → lo ≤ values (off+j) ∧ values (off+j) ≤ hi
  bottom : ∃ j, j < len ∧ lo = values (off+j)
  top : ∃ j, j < len ∧ hi = values (off+j)

def FitsBelow (values : Words) (off len : Nat) (limit : Word) :=
  ∀ j, j < len → values (off+j) < limit

theorem iff_all {values off len lo hi} (b : Part values off len lo hi) (limit : Word) :
    hi < limit ↔ FitsBelow values off len limit := by
  constructor
  · intro h j hj
    have le := (b.between j hj).2
    exact Nat.lt_of_le_of_lt le h
  · intro h
    obtain ⟨j,lt,e⟩ := b.top
    rw [e]
    exact h _ lt

theorem lifted {m : Memory} {base : Word} {v : Values} {off len : Nat} {lo hi : Word}
    (left : Exact .lower (inputs m (addr base off) v) (span 128 len) lo)
    (right : Exact .upper (inputs m (addr base off) v) (span 128 len) hi) :
    Part (data m base) off len lo hi := by
  have atIndex (j : Nat) :
      low (inputs m (addr base off) v (128+j)) = data m base (off+j) := by
    simp [inputs,data,plus,show ¬ 128+j < 128 by omega]
  constructor
  · intro j h
    rw [←atIndex]
    have bit := (span_mem 128 len (128+j)).mpr (by omega)
    exact ⟨left.bound _ bit,right.bound _ bit⟩
  · obtain ⟨i,bit,e⟩ := left.taken
    rw [span_mem] at bit
    refine ⟨i-128,by omega,?_⟩
    rw [←atIndex,show 128+(i-128)=i by omega,e]
  · obtain ⟨i,bit,e⟩ := right.taken
    rw [span_mem] at bit
    refine ⟨i-128,by omega,?_⟩
    rw [←atIndex,show 128+(i-128)=i by omega,e]

-- No restriction on the order or shape of the reduction tree.
theorem splice {values off n k lo hi a b}
    (x : Part values off n lo hi) (y : Part values (off+n) k a b) :
    Part values off (n+k) (pick .lower a lo) (pick .upper hi b) := by
  constructor
  · intro j h
    by_cases early : j < n
    · have p := x.between j early
      exact ⟨other (k:=.lower) p.1,weaken (k:=.upper) p.2⟩
    · have p := y.between (j-n) (by omega)
      rw [show off+n+(j-n)=off+j by omega] at p
      exact ⟨weaken (k:=.lower) p.1,other (k:=.upper) p.2⟩
  · simp only [pick]
    split
    · obtain ⟨i,h,e⟩ := y.bottom
      exact ⟨n+i,by omega,by rw [←Nat.add_assoc,e]⟩
    · obtain ⟨i,h,e⟩ := x.bottom
      exact ⟨i,by omega,e⟩
  · simp only [pick]
    split
    · obtain ⟨i,h,e⟩ := y.top
      exact ⟨n+i,by omega,by rw [←Nat.add_assoc,e]⟩
    · obtain ⟨i,h,e⟩ := x.top
      exact ⟨i,by omega,e⟩

theorem narrow {m base off len lo hi} (b : Part (data m base) off len lo hi) :
    low lo = lo ∧ low hi = hi := by
  obtain ⟨i,_,p⟩ := b.bottom
  obtain ⟨j,_,q⟩ := b.top
  rw [p,q]
  exact ⟨Calls.low_low _,Calls.low_low _⟩

theorem valid {r : Regs} {m lo hi} (p : Part (data m (r 0)) 0 (low (r 1)).toNat lo hi)
    (pass : hi < low (r 2)) : Scan.Before r m (low (r 1)) := by
  intro i h
  have key := (iff_all p _).mp pass i.toNat h
  simpa [data,addr,Scan.key] using key

end Envelope

namespace Envelope
open Lanes Lap Route

-- A proof client names two scalar results, vector clobbers and the
-- base. The symbolic file must justify every transformation below.
def collect (r : Regs) (f : File) (v : Values) : Regs :=
  fun i => scalar v f i (r i)

theorem retained {f : File} {r v} {i : Nat} (bounded : i < 32)
    (unchanged : i ∉ writes f) : collect r f v i = r i := by
  have none : f.x i = Option.none := by
    cases h : f.x i
    · rfl
    · exact False.elim (unchanged (by simp [writes,bounded,h]))
  simp only [collect,scalar,none]

def wants (width : Nat) : Demand :=
  ⟨16,width,[16,17],0xf00ff,[(16,.upper,span 128 width),(17,.lower,span 128 width)]⟩

def reduced (r : Regs) (f : File) (m : Memory) (v : Values) :=
  collect r f (inputs m (r 16) v)

theorem interpret {ws width} (cert : accepts (wants width) ws) :
    ∃ f, run 16 ws {} = some f ∧ addresses f = List.range width ∧
      writes f = [16,17] ∧ f.touched = 0xf00ff ∧
      ∀ (r : Regs) (m : Memory) (off : Nat) (v : Values),
        r 16 = addr (r 0) off →
        Part (data m (r 0)) off width (reduced r f m v 17) (reduced r f m v 16) := by
  obtain ⟨f,runOK,access,writesOK,changed,terms⟩ := evidence cert
  refine ⟨f,runOK,access,writesOK,changed,?_⟩
  intro r m off v eq
  unfold reduced collect
  rw [eq]
  exact lifted (v:=v)
    (terms 17 .lower (span 128 width) (by simp [wants]) _ _)
    (terms 16 .upper (span 128 width) (by simp [wants]) _ _)

-- A second use, for code carrying an arbitrary earlier maximum across
-- blocks in four vector lanes. The scalar branch tests both inputs.
theorem carried {f : File} {r start width : Nat} (off : start+4 ≤ 128)
    (cert : sources f r .upper = some (span start 4 ||| span 128 width))
    (base : Word) (m : Memory) (v : Values) (limit old : Word) :
    scalar (inputs m base v) f r old < limit ↔
      (∀ i, i < 4 → low (v (start+i)) < limit) ∧ FitsBelow (data m base) 0 width limit := by
  have pass := result cert (inputs m base v) old
  constructor
  · intro ok
    have smaller : ∀ i, (span start 4 ||| span 128 width).testBit i →
        low (inputs m base v i) < limit :=
      fun i bit => Nat.lt_of_le_of_lt (pass.bound i bit) ok
    constructor
    · intro i hi
      have bit : (span start 4 ||| span 128 width).testBit (start+i) := by
        rw [Nat.testBit_or,Bool.or_eq_true]
        exact .inl ((span_mem _ _ _).mpr (by omega))
      simpa [inputs,show start+i < 128 by omega] using smaller _ bit
    · intro i hi
      have bit : (span start 4 ||| span 128 width).testBit (128+i) := by
        rw [Nat.testBit_or,Bool.or_eq_true]
        exact .inr ((span_mem _ _ _).mpr (by omega))
      simpa [inputs,data,show ¬128+i < 128 by omega] using smaller _ bit
  · rintro ⟨prev,words⟩
    obtain ⟨i,bit,e⟩ := pass.taken
    rw [Nat.testBit_or,Bool.or_eq_true,span_mem,span_mem] at bit
    rw [e]
    rcases bit with h|h
    · have x := prev (i-start) (by omega)
      simpa [inputs,show i < 128 by omega,show start+(i-start)=i by omega] using x
    · have x := words (i-128) (by omega)
      simpa [inputs,data,show ¬ i < 128 by omega] using x

def observe (stops : List Nat) : Policy Log Outcome :=
  {tracing 0 true with
   exits := stops
   done := fun _ _ _ => none
   obs := fun s l a => match a with
     | .exit dst => some (.done s.r (BitVec.ofNat 64 dst) l)
     | _ => none}

def merged (r : Regs) : Regs :=
  change (change r 9 (pick .upper (low (r 9)) (low (r 16)))) 10
    (pick .lower (low (r 17)) (low (r 10)))

def choose (pass replay : Nat) (r : Regs) (m : Memory) : Outcome :=
  let t := merged r
  .done t (BitVec.ofNat 64 (if low (t 9) < low (r 8) then pass else replay)) ⟨m,[]⟩

theorem merge {m : Memory} {base : Word} {r : Regs} {n width : Nat}
    (prev : Part (data m base) 0 n (r 10) (r 9))
    (next : Part (data m base) n width (r 17) (r 16)) :
    Part (data m base) 0 (n+width) (merged r 10) (merged r 9) := by
  have x := splice prev (k:=width) (a:=r 17) (b:=r 16) (by simpa using next)
  simpa only [merged,change,show (10 == 10) = true from rfl,show (9 == 10) = false from rfl,
    show (9 == 9) = true from rfl, Bool.false_eq_true,ite_true,ite_false,
    (narrow prev).1,(narrow prev).2,(narrow next).1,(narrow next).2] using x

end Envelope

namespace Envelope
open Route Lap Lanes

inductive Prefix (d : Words) : Nat → Word → Word → Prop
  | start : Prefix d 0 0xffffffff 0
  | some {n a b} : Part d 0 n a b → Prefix d n a b

theorem push {m : Memory} {base : Word} {r : Regs} {n width : Nat}
    (prev : Prefix (data m base) n (r 10) (r 9))
    (next : Part (data m base) n width (r 17) (r 16)) :
    Part (data m base) 0 (n+width) (merged r 10) (merged r 9) := by
  generalize h : r 10 = a at prev
  generalize g : r 9 = b at prev
  cases prev with
  | some p =>
    rw [←h,←g] at p
    exact merge p next
  | start =>
    obtain ⟨l,u⟩ := narrow next
    have le : r 17 ≤ 0xffffffff := by
      rw [BitVec.le_def]
      have eq := congrArg BitVec.toNat l
      simp [low] at eq
      change (r 17).toNat ≤ 4294967295
      omega
    have lo : merged r 10 = r 17 := by
      change pick .lower (low (r 17)) (low (r 10)) = _
      rw [h,l]
      change (if r 17 < 0xffffffff then r 17 else 0xffffffff) = _
      split
      · rfl
      · rename_i neg
        rw [BitVec.lt_def] at neg
        exact BitVec.eq_of_toNat_eq (Nat.le_antisymm (Nat.le_of_not_lt neg) le)
    have hi : merged r 9 = r 16 := by
      change pick .upper (low (r 9)) (low (r 16)) = _
      rw [g,u]
      change (if 0 < r 16 then r 16 else 0) = _
      split
      · rfl
      · rename_i neg
        rw [BitVec.lt_def] at neg
        exact BitVec.eq_of_toNat_eq (Nat.le_antisymm (Nat.zero_le _) (Nat.le_of_not_lt neg))
    rw [lo,hi,Nat.zero_add]
    exact next
end Envelope
