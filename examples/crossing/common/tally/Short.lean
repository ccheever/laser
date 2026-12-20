-- @ref LLP 0049.017.014#carrying-a-vector-result
import Search

namespace Short
open Route Lanes Lap Envelope

-- One post-indexed scan. Only the accumulated count and the original
-- bounds travel to the client. There is no extrema claim on this path.
structure Plan where
  header : Nat
  pass : Nat
  fail : Nat
  start : Batch.Cut
  body : Batch.Cut

def initial (r : Regs) := change (change r 9 (low (r 2))) 10 0x200000000
def loaded (r : Regs) (m : Memory) := change (change r 11 (low (m (r 0+0)))) 0 (r 0+4)
def advanced (r : Regs) (m : Memory) :=
  change (change (loaded r m) 10 (r 10+1)) 9 (r 9-1)
def log (r : Regs) (m : Memory) : Log := ⟨m,[.read (r 0+0)]⟩

structure Equations (p : Plan) : Prop where
  enter : ∀ r m, p.start r m =
    if (low (r 2) == 0) != false then Batch.exit p.pass r m
    else Batch.exit p.header (initial r) m
  step : ∀ r m, p.body r m =
    if low (low (m (r 0+0))) < low (r 8) then
      if r 9 = 1 then Search.edge p.pass (advanced r m) (log r m)
      else Search.edge p.header (advanced r m) (log r m)
    else Search.edge p.fail (loaded r m) (log r m)

inductive Path (p : Plan) (m : Memory) (base width : Word) : Regs → Regs → Nat → Prop
  | last {r out pc} : Within base width (r 0+0) →
    p.body r m = Search.edge pc out (log r m) → Path p m base width r out pc
  | next {r t out pc} : Within base width (r 0+0) →
    p.body r m = Search.edge p.header t (log r m) →
    Path p m base width t out pc → Path p m base width r out pc

def FirstBad (d : Words) (n : Nat) (limit : Word) :=
  ∃ k, k < n ∧ FitsBelow d 0 k limit ∧ ¬ d k < limit

def Failure (d : Words) (n : Nat) (limit code : Word) :=
  ∃ k, k < n ∧ FitsBelow d 0 k limit ∧ ¬ d k < limit ∧ code = 0x200000000 + BitVec.ofNat 64 k

def Answer (p : Plan) (d : Words) (n : Nat) (limit : Word) (t : Regs) (pc : Nat) :=
  (pc = p.pass ∧ FitsBelow d 0 n limit) ∨ (pc = p.fail ∧ Failure d n limit (t 10))

theorem loop {p : Plan} (rules : Equations p) (r : Regs) (m : Memory)
    (base width : Word) (n i : Nat) (fit : Fits base width) (len : width.toNat = n)
    (tag : r 10 = 0x200000000 + BitVec.ofNat 64 i) (ptr : r 0 = addr base i)
    (count : (r 9).toNat = n-i) (more : i < n)
    (valid : FitsBelow (data m base) 0 i (low (r 8))) :
    ∃ out pc, Path p m base width r out pc ∧ Answer p (data m base) n (low (r 8)) out pc := by
  have inside : Within base width (r 0+0) := by
    simp [ptr]
    exact natural fit (by omega)
  have raw := rules.step r m
  have key : low (low (m (r 0+0))) = data m base i := by
    simp [Calls.low_low,ptr,data]
  rw [key] at raw
  by_cases ok : data m base i < low (r 8)
  · rw [ite_eq_left ok] at raw
    have all : FitsBelow (data m base) 0 (i+1) (low (r 8)) := by
      intro j h
      by_cases lt : j < i
      · exact valid j lt
      · rw [Nat.zero_add,show j=i by omega]
        exact ok
    by_cases one : r 9 = 1
    · rw [ite_eq_left one] at raw
      rw [one] at count
      change 1 = n-i at count
      rw [show i+1=n by omega] at all
      exact ⟨_,_,.last inside raw,.inl ⟨rfl,all⟩⟩
    · rw [ite_eq_right one] at raw
      have ne : (r 9).toNat ≠ 1 := fun h => one (BitVec.eq_of_toNat_eq h)
      have left : (advanced r m 9).toNat = n-(i+1) := by
        change (r 9-1).toNat = _
        have le : (1 : Word) ≤ r 9 := by rw [BitVec.le_def]; change 1 ≤ _; omega
        rw [BitVec.toNat_sub_of_le le]
        change (r 9).toNat-1 = _
        omega
      have off : advanced r m 0 = addr base (i+1) := by
        change r 0+4 = _
        rw [ptr,←plus]
        rfl
      have updated : advanced r m 10 = 0x200000000 + BitVec.ofNat 64 (i+1) := by
        change r 10+1 = _
        rw [tag,BitVec.ofNat_add,BitVec.add_assoc]
        rfl
      obtain ⟨out,pc,path,result⟩ := loop rules (advanced r m) m base width n (i+1)
        fit len updated off left (by omega) all
      exact ⟨_,_,.next inside raw path,result⟩
  · rw [ite_eq_right ok] at raw
    exact ⟨_,_,.last inside raw,.inr ⟨rfl,i,more,valid,ok,tag⟩⟩
termination_by n-i
decreasing_by omega

def Trace (p : Plan) (m : Memory) (r out : Regs) (pc : Nat) :=
  (p.start r m = Batch.exit p.pass r m ∧ out = r ∧ pc = p.pass) ∨
  (p.start r m = Batch.exit p.header (initial r) m ∧ Path p m (r 0) (low (r 2)) (initial r) out pc)

theorem complete {p : Plan} (rules : Equations p) (r : Regs) (m : Memory)
    (fit : Fits (r 0) (low (r 2))) :
    ∃ out pc, Trace p m r out pc ∧
      Answer p (data m (r 0)) (low (r 2)).toNat (low (r 8)) out pc := by
  have raw := rules.enter r m
  simp at raw
  by_cases empty : low (r 2) = 0#64
  · rw [ite_eq_left empty] at raw
    refine ⟨r,p.pass,.inl ⟨raw,rfl,rfl⟩,.inl ⟨rfl,?_⟩⟩
    intro i h
    rw [empty] at h
    exact False.elim (Nat.not_lt_zero i h)
  · rw [ite_eq_right empty] at raw
    have pos : 0 < (low (r 2)).toNat := Nat.pos_of_ne_zero (fun h => empty (BitVec.eq_of_toNat_eq h))
    obtain ⟨out,pc,path,result⟩ := loop rules (initial r) m (r 0) (low (r 2)) (low (r 2)).toNat 0 fit rfl rfl
      (by change r 0 = _; simp [addr]) rfl pos (by intro i h; omega)
    exact ⟨_,_,.inr ⟨raw,path⟩,result⟩

end Short
