-- @ref LLP 0049.017.014#chunk-contracts
import Grant
import Client

namespace Transfer
open Route Lap Regions PublicCall PacketView Envelope

-- P indexes in natural cells, K addresses in bytes. Allow any offset
-- and arbitrary outside addresses disjoint from the declared regions.
-- Observe the actual final store even for those outside addresses.
def n (r : Regs) := (low (r 1)).toNat
def k (r : Regs) := (low (r 2)).toNat

structure View (r : Regs) (o : Nat) where
  pos : Nat → Word
  aligned : ∀ j, (pos j).toNat % 4 = 0
  inside : ∀ i, i < n r → pos (o+i) = addr (r 0) i
  outside : ∀ j, j < o ∨ o+n r ≤ j →
    ¬(stack r).has (pos j) ∧ ¬(output r).has (pos j) ∧ ¬(packet r).has (pos j)

variable {r : Regs} {o : Nat} {m after : Memory}

def store (v : View r o) (m : Memory) : O2.Store :=
  fun j => (low (m (v.pos j))).toNat

def status (w : Word) := w.toNat / O2.word + w.toNat % O2.word

theorem width {i : Nat} (lt : i < O2.word) :
    status (0x200000000 + BitVec.ofNat 64 i) = i+2 := by
  unfold O2.word at lt
  unfold status O2.word
  rw [BitVec.toNat_add, BitVec.toNat_ofNat]
  change (8589934592 + i%2^64)%2^64/4294967296 + (8589934592 + i%2^64)%2^64%4294967296 = _
  omega

theorem cell (v : View r o) {i : Nat} (hi : i < n r) (mem : Memory) :
    store v mem (o+i) = (data mem (r 0) i).toNat := by
  rw [store,v.inside i hi];rfl

theorem limit (valid : k r ≤ n r) : (low (r 1-r 2)).toNat = n r-k r := by
  have eq' := Slot.sub (Calls.low_low (r 1)).symm (rfl : low (r 2) = low (r 2))
  rw [eq',Slot.sub (rfl : low (low (r 1)) = low (low (r 1))) (Calls.low_low (r 2)).symm,
    Batch.low_nat,BitVec.toNat_sub_of_le valid]
  unfold n k
  have cap : (low (r 1)).toNat < 4294967296 := by rw [Batch.low_nat];omega
  exact Nat.mod_eq_of_lt (by omega)

theorem unchanged (layout : Layout r) (v : View r o) (same : Same r m after)
    (outer : Exterior r m after) : store v after = store v m := by
  funext j
  by_cases far : j < o ∨ o+n r ≤ j
  · obtain ⟨a,b,c⟩ := v.outside j far
    rw [store,store,outer _ a b c]
  let i := j-o
  have hi : i < n r := by unfold i;omega
  have inside : (packet r).has (addr (r 0) i) :=
    natural (n:=low (r 1)) (Nat.le_of_lt layout.data) hi
  rw [show j=o+i by unfold i;omega,cell v hi,cell v hi,data,data,same _ inside]


-- This change of coordinates is injective only on the bounded loan.
theorem byte (layout : Layout r) {i : Nat} (hi : i < n r) :
    (addr (r 0) i).toNat = (r 0).toNat + 4*i := by
  have cap := layout.data
  unfold n at hi
  unfold addr
  have h : (BitVec.ofNat 64 i).toNat = i := by
    rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  have mul : (BitVec.ofNat 64 i*4).toNat = i*4 :=
    (BitVec.toNat_mul_of_lt (by rw [h];change i*4 < 2^64;omega)).trans (by rw [h];rfl)
  rw [BitVec.toNat_add_of_lt (by rw [mul];omega),mul,Nat.mul_comm i]

theorem counted {t : Scatter.Targets} {u : Nat → Nat} {a : Word} {j i d : Nat}
    (eq : ∀ x, i ≤ x → x < i+d → (t x = a ↔ u x = j)) :
    Scatter.hits t a i d = (O2.targets u i d).count j := by
  induction d generalizing i with
  | zero => rfl
  | succ d ih =>
    have tail := ih (i:=i+1) (fun x lo hi => eq x (by omega) (by omega))
    have one := eq i (by omega) (by omega)
    rw [Scatter.hits,O2.targets,tail]
    by_cases toHere : t i = a
    · rw [ite_eq_left toHere,one.mp toHere,List.count_cons_self]
    · rw [ite_eq_right toHere,List.count_cons_of_ne (mt one.mpr toHere)]

theorem total (v : Word) (d : Nat) :
    (low (Scatter.add v d)).toNat = ((low v).toNat + d) % O2.word := by
  rw [Scatter.add]
  split
  · next eq =>
    rw [eq,Nat.add_zero,Nat.mod_eq_of_lt]
    rw [Batch.low_nat];unfold O2.word;omega
  rw [Calls.low_low,Batch.low_nat,BitVec.toNat_add,BitVec.toNat_ofNat]
  unfold O2.word
  rw [Nat.mod_mod_of_dvd _ (show 4294967296 ∣ 2^64 by decide),Nat.add_mod,
    Nat.mod_mod_of_dvd _ (show 4294967296 ∣ 2^64 by decide),←Nat.add_mod]

theorem converted (layout : Layout r) (v : View r o) (ok : k r ≤ n r)
    (all : ∀ i, i < k r → store v m (o+i) < n r-k r)
    {j : Nat} (hj : j < n r) :
    Scatter.hits (target r m) (addr (r 0) j) 0 (k r) =
      (O2.targets (fun i => o+k r+store v m (o+i)) 0 (k r)).count (o+j) := by
  apply counted
  intro x _ hi
  rw [Nat.zero_add] at hi
  have fit : k r + store v m (o+x) < n r := by have := all x hi;omega
  have pt : target r m x = addr (r 0) (k r + store v m (o+x)) := by
    rw [←plus,cell v (Nat.lt_of_lt_of_le hi ok),target,k,addr,addr]
    simp
  rw [pt,←BitVec.toNat_inj,byte layout fit,byte layout hj]
  omega

theorem accepted (layout : Layout r) (v : View r o) (ok : k r ≤ n r)
    (all : Producer.All r m) (updated : Updated r m after)
    (keys : Keys r m after) (outer : Exterior r m after) :
    O2.Packet (store v m) o (n r) (k r) (0,store v after) := by
  have safe (i) (hi : i < k r) : store v m (o+i) < n r-k r := by
    have bound := all i hi
    rw [Nat.zero_add,BitVec.lt_def,limit ok] at bound
    rw [cell v (Nat.lt_of_lt_of_le hi ok)]
    exact bound
  rw [O2.Packet,ite_eq_right (Nat.not_lt.mpr ok)]
  refine .inr ⟨safe,rfl,?_,?_⟩
  · intro j
    by_cases far : j < o ∨ o+n r ≤ j
    · obtain ⟨a,b,c⟩ := v.outside j far
      have absent : (O2.targets (fun i => o+k r+store v m (o+i)) 0 (k r)).count j = 0 := by
        apply O2.outside
        intro i _ hi
        have bound := safe i (by omega)
        dsimp;omega
      change store v after j = _
      rw [absent,Nat.add_zero,store,outer _ a b c,store,Nat.mod_eq_of_lt]
      rw [Batch.low_nat];unfold O2.word;omega
    let i := j-o
    have h : i < n r := by unfold i;omega
    have inside : (packet r).has (addr (r 0) i) :=
      natural (n:=low (r 1)) (Nat.le_of_lt layout.data) h
    change store v after j = _
    rw [show j = o+i by unfold i;omega,←converted layout v ok safe h, cell v h,cell v h,
      data,data,updated _ inside,total]
    rfl
  · intro j outside
    by_cases far : j < o ∨ o+n r ≤ j
    · obtain ⟨a,b,c⟩ := v.outside j far
      change store v after j = _
      rw [store,outer _ a b c];rfl
    let i := j-o
    have h : i < n r := by unfold i;omega
    change store v after j = _
    rw [show j = o+i by unfold i;omega,cell v h,keys i (by change i < k r;unfold i;omega),cell v h]

theorem rejected (layout : Layout r) (v : View r o)
    {w : Word} (bad : (low (r 1) < low (r 2) ∧ w = 0x100000000) ∨
      (¬low (r 1) < low (r 2) ∧ Producer.Bad r m w))
    (same : Same r m after) (outer : Exterior r m after) :
    O2.Packet (store v m) o (n r) (k r) (status w,store v after) := by
  rw [unchanged layout v same outer,O2.Packet]
  rcases bad with ⟨h,rfl⟩|⟨ok,i,hi,before,wrong,tag⟩
  · rw [ite_eq_left (show n r < k r from h)];rfl
  have valid : k r ≤ n r := Nat.le_of_not_lt ok
  rw [ite_eq_right (Nat.not_lt.mpr valid)]
  refine .inl ⟨i,hi,?_,?_,?_⟩
  · intro j hj
    have bound := before j hj
    rw [BitVec.lt_def,Nat.zero_add,limit valid] at bound
    rw [cell v (Nat.lt_of_lt_of_le (Nat.lt_trans hj hi) valid)]
    exact bound
  · rw [BitVec.lt_def,limit valid] at wrong
    rw [cell v (Nat.lt_of_lt_of_le hi valid)]
    exact Nat.le_of_not_lt wrong
  · rw [tag,width]
    rw [Batch.low_nat] at hi
    unfold O2.word
    omega

-- A public status alone does not bind the provider's representation.
def Tagged (r : Regs) (w : Word) :=
  w = 0 ∨ w = 0x100000000 ∨ ∃ i : Nat, i < k r ∧ w = 0x200000000 + BitVec.ofNat 64 i

def Kept (r u : Regs) := u 19 = r 19 ∧ u 20 = r 20 ∧ u 21 = r 21 ∧ u 22 = r 22

theorem collisions :
    status 1 = status 0x100000000 ∧ ¬ Tagged Framed.Example.publicArgs 1 ∧
      ∀ r, ¬ Kept r (change r 19 (r 19+1)) := by
  refine ⟨rfl,?_,?_⟩
  · rintro (a|a|⟨i,hi,h⟩)
    · contradiction
    · contradiction
    change i < 9 at hi
    rw [←BitVec.toNat_inj,BitVec.toNat_add,BitVec.toNat_ofNat] at h
    change 1 = (8589934592 + i%2^64)%2^64 at h
    omega
  · intro r h
    have bad : r 19+1 = r 19 := h.1
    simp at bad

-- Read the status from the returned memory. A refused or wrong
-- transfer is never a P result. Caller and validator fuel are separate.
def Delivers (v : View r o) (m : Memory) (trail : List Event) (z : Option Outcome) :=
  ∃ u final, z = some (.done u (r 30) final) ∧ u 0 = 0 ∧ u 31 = r 31 ∧
    trail <:+ final.events ∧ Kept r u ∧ Tagged r (Slot.load64 final.mem (r 3)) ∧ Exterior r m final.mem ∧
    O2.Packet (store v m) o (n r) (k r)
      (status (Slot.load64 final.mem (r 3)),store v final.mem)

theorem publish {trail : List Event} {z : Option Outcome} {w : Word} {events : List Event}
    (v : View r o) (outer : Exterior r m (Slot.put64 after (r 3) w))
    (tag : Tagged r w) (log : trail <:+ events) (final : Final r w after events z)
    (law : O2.Packet (store v m) o (n r) (k r) (status w,store v (Slot.put64 after (r 3) w))) :
    Delivers v m trail z := by
  obtain ⟨u,done,zero,a,b,c,d,_,_,sp,value,_⟩ := final
  refine ⟨u,_,done,zero,sp,log.trans (List.suffix_append _ _),⟨a,b,c,d⟩,?_,outer,?_⟩
  · dsimp only;rw [value];exact tag
  dsimp only
  rw [value]
  exact law

variable {p : Mapped.Images} {l : Log}

theorem pair {es : List Event} {l : Log} (h : es <:+ l.events) (a : Word) :
    es <:+ (Framed.read l a).events := h.trans (List.suffix_append [_,_] _)

theorem lift {out e z} (layout : Layout r) (v : View r o)
    (result : Returned.Answer p r l out e z) : Delivers v l.mem (e ++ (start r l).events) z := by
  rcases result with ⟨valid,all,body,hist,_,_,_,_,writes,final,updated,keys,_,_,_,_,outer⟩|
    ⟨word,bad,outer,same,final⟩
  · refine publish v outer (.inl rfl) ?_ final
      (accepted layout v (Nat.le_of_not_lt valid) all updated keys outer)
    have logged : e ++ (start r l).events <:+ body.events := by
      rw [writes]
      simp only [Framed.leave,Framed.read,Framed.saved,Framed.save,loadArgs]
      repeat first
        | exact List.suffix_refl _
        | apply List.IsSuffix.trans _ (List.suffix_cons _ _)
        | apply List.IsSuffix.trans _ (List.suffix_append _ _)
    exact pair logged _
  refine publish v outer ?_ (pair (l:=⟨out.stack,e ++ (start r l).events⟩)
    (List.suffix_refl _) (out.r 31+16)) final (rejected layout v bad same outer)
  rcases bad with ⟨_,tag⟩|⟨_,i,hi,_,_,tag⟩
  · exact .inr (.inl tag)
  exact .inr (.inr ⟨i,hi,tag⟩)

-- Retain the validator's actual execution and read grant separately
-- from the public law. Invalid widths admit no key reads.
def Validated (p : Mapped.Images) (r : Regs) (l : Log) (body : Direct.Body Log) (trail : List Event) :=
  ∃ out ws rs, List.map Prod.fst ws = Slot.Output.writes out ∧
    (∀ x ∈ rs, ¬low (r 1) < low (r 2) ∧ Within (r 0) (low (r 2)) x) ∧
    trail = Returned.history ws rs ++ (start r l).events ∧
    Responds p body r l out (Returned.history ws rs)

def Validation (p : Mapped.Images) (r : Regs) (l : Log) (fuel : Nat) :=
  Validated p r l (machine p.validator (fun _ => fuel))

theorem project {body : Nat → Direct.Body Log} (layout : Layout r) (v : View r o)
    (covered : Returned.Covered body p r l) :
    ∃ ticks, ∀ extra, ∃ trail, Validated p r l (body (extra+ticks)) trail ∧
      (∀ t pc u, executeAll p (body (extra+ticks)) r l 34 = some (.done t pc u) →
        Grant.Published r l.events (Slot.load64 u.mem (r 3)) u.events) ∧
      Delivers v l.mem trail (executeAll p (body (extra+ticks)) r l 34) := by
  obtain ⟨ticks,out,ws,rs,addr,fields,sp,grant,proof⟩ := covered
  exact ⟨ticks,fun extra => ⟨_,⟨out,ws,rs,addr,grant,rfl,(proof extra).1⟩,
    Grant.linked layout sp (fun w => Grant.validation w (addr.trans fields) grant l) (proof extra).2,
    lift layout v (proof extra).2⟩⟩

theorem transfer (h : Verified p) (b : Returned.Blocks p.validator)
    (w : Returned.Outputs p.validator) (layout : Layout r) (v : View r o)
    (size : k r ≤ n r → k r ≤ 63) (l : Log) :
    ∃ ticks, ∀ extra, ∃ trail, Validation p r l (extra+ticks) trail ∧
      (∀ t pc u, Returned.live p r l (extra+ticks) = some (.done t pc u) →
        Grant.Published r l.events (Slot.load64 u.mem (r 3)) u.events) ∧
      Delivers v l.mem trail (Returned.live p r l (extra+ticks)) := by
  have small : ¬low (r 1) < low (r 2) → ¬63 < low (r 2) := by
    intro ok
    exact Nat.not_lt.mpr (size (Nat.le_of_not_lt ok))
  exact project layout v (Returned.publicCall (l:=l) h b w layout small)

-- A bad ABI mapping can pass every success, yet fail at the first
-- invalid key and even accept a width error.
theorem wrongStatus :
    let lowOnly := fun w : Word => (low w).toNat
    lowOnly 0 = status 0 ∧ lowOnly 0x100000000 ≠ status 0x100000000 ∧
      lowOnly 0x200000004 ≠ status 0x200000004 := by decide

end Transfer
