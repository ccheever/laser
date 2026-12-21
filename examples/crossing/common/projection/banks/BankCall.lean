-- @ref LLP 0049.017.014#chunk-contracts
import BankSites
import Retention

namespace BankSites
open O2.ISA FindRow
open LaserP.Retention
set_option maxRecDepth 12000
set_option maxHeartbeats 2500000

-- The local equality checks reduce decoding of the actual linked words.
local macro "word" : tactic =>
  `(tactic| exact ⟨by decide,rfl,by intro h; cases h⟩)

theorem located : Scans locate := by
  apply scans
  · constructor <;> word
  all_goals constructor <;> word

theorem indexed : ReaderISA.Executes peek false := by
  open ReaderISA in
    refine forked (i := 6) (j := 9) ?_ (direct ?_) ?_ ?_ ?_
    all_goals first | word | constructor <;> word

variable {n : Nat} {s : K} {owner : Store n} {b : Fin n}

-- Equal bytes alone would allow the wrong bank to be selected.
theorem held (a : Store n) (events : List (Event n)) (id : Nat) (issued : id ≤ a.issued)
    (live : Event.release id ∉ events) : (run a events).lease id = a.lease id := by
  induction events generalizing a with
  | nil => rfl
  | cons e rest ih =>
    have different : Event.release id ≠ e := fun h => live (List.mem_cons.mpr (.inl h))
    change (run (step a e) rest).lease id = _
    rw [ih _ (Nat.le_trans issued (monotone a e)) (fun h => live (List.mem_cons.mpr (.inr h)))]
    cases e with
    | refuse | close => rfl
    | release j =>
      have other : id ≠ j := fun h => different (by rw [h])
      simp [step,other]
    | publish _ _ => rw [step]; split <;> rfl
    | acquire =>
      rw [step]
      split <;> simp [Nat.ne_of_lt (Nat.lt_succ_of_le issued)]

def pin (p : U) (i : Nat) := p + uv (4*i)

def Protected (s : K) (p x : U) :=
  ∃ i, i < size s ∧ (Within (slot s i) 8 x ∨ Within (pin p i) 4 x)
def Separate (s : K) (p scratch : U) :=
  ∀ x, Protected s p x → ¬Within scratch 8 x

structure Frame (s : K) (p : U) (m afterMem : O2.ISA.Mem) : Prop where
  stable : Stable m afterMem
  kept : ∀ x, Protected s p x → afterMem.cells x = m.cells x

theorem saved {p scratch : U} (mem : O2.ISA.Mem) (value : U) (wr : mem.canWrite scratch 8)
    (apart : Separate s p scratch) : Frame s p mem (mem.write64 scratch value) :=
  ⟨stable64 _ _ _ wr,fun x h => cell64 _ _ _ _ (apart x h)⟩

theorem Frame.thenKeep {p : U} {m t u : O2.ISA.Mem} (first : Frame s p m t)
    (next : Frame s p t u) : Frame s p m u :=
  ⟨first.stable.next next.stable,fun x h => (next.kept x h).trans (first.kept x h)⟩

-- Representation invariant owed by the store implementation. An
-- occupied row has the right pin. Each live id has a physical row.
structure Rows (a : Store n) (s : K) (p : U) : Prop where
  sound : ∀ i, i < size s → tag s i ≠ 0 →
    ∃ b, a.lease (tag s i).toNat = some b ∧ (s.mem.read32 (pin p i)).toNat = b.val+1
  complete : ∀ id b, a.lease id = some b →
    ∃ i, i < size s ∧ (tag s i).toNat = id

structure Table (a : Store n) (s : K) (p : U) : Prop extends Rows a s p where
  scratch : Separate s p (s.x 5)
  readable : ∀ i, i < size s → s.mem.canRead (pin p i) 4

def ValidName (s : K) := s.x 2 ≠ 0 ∧ s.x 2 = s.x 3 ∧ s.x 4 ≠ 0

variable {p : U} {v : Nat} {t : K}

theorem present (table : Rows owner s p) (name : ValidName s)
    (lease : owner.lease (s.x 4).toNat = some b) (result : Result s v) :
    ∃ i, i < size s ∧ v = i+1 ∧ tag s i = s.x 4 ∧
      (s.mem.read32 (pin p i)).toNat = b.val+1 := by
  obtain ⟨j,small,h⟩ := table.complete _ _ lease
  have nz : s.w 1 ≠ 0 := by
    intro zero
    rw [size,zero] at small
    exact Nat.not_lt_zero _ small
  rw [Result,ite_eq_left ⟨name.1,name.2.1,name.2.2,nz⟩] at result
  rcases result with ⟨_,no⟩ | ⟨i,_,hi,code,yes,_⟩
  · have hit : matchId s j = true := beq_iff_eq.mpr (BitVec.eq_of_toNat_eq h)
    rw [no j (Nat.zero_le _) small] at hit
    contradiction
  have same : tag s i = s.x 4 := beq_iff_eq.mp yes
  obtain ⟨dst,auth,value⟩ := table.sound i hi (same.symm ▸ name.2.2)
  rw [same,lease] at auth
  have eq := Option.some.inj auth
  exact ⟨i,hi,code,same,eq.symm ▸ value⟩

theorem absent (table : Rows owner s p)
    (dead : ¬ValidName s ∨ owner.lease (s.x 4).toNat = none)
    (result : Result s v) : v = 0 := by
  unfold Result at result
  split at result
  · rename_i ok
    have no := dead.resolve_left (fun h => h ⟨ok.1,ok.2.1,ok.2.2.1⟩)
    rcases result with ⟨z,_⟩ | ⟨i,_,hi,_,yes,_⟩
    · exact z
    have same : tag s i = s.x 4 := beq_iff_eq.mp yes
    obtain ⟨_,auth,_⟩ := table.sound i hi (same.symm ▸ ok.2.2.1)
    rw [same,no] at auth
    contradiction
  exact result

theorem write (done : Done s v t) :
    t.mem = s.mem.write64 (s.x 5) (uv v) ∧ t.x 0 = 0 ∧ t.sp = s.sp ∧ t.x 30 = s.x 30 := by
  obtain ⟨x,f,rfl⟩ := done
  exact ⟨rfl,rfl,rfl,rfl⟩

theorem answer (done : Done s v t) (small : v < 2^32) :
    (t.mem.read64 (s.x 5)).toNat = v := by
  rw [(write done).1,read64Write]
  exact Nat.mod_eq_of_lt (by omega : v < 2^64)

theorem pinIntact {m : O2.ISA.Mem} (frame : Frame s p s.mem m) (i : Nat) (hi : i < size s) :
    m.read32 (pin p i) = s.mem.read32 (pin p i) := by
  have atByte (j : Nat) (hj : j < 4) :
      m.read8 (pin p i + uv j) = s.mem.read8 (pin p i + uv j) := by
    apply read8Same
    exact frame.kept _ ⟨i,hi,.inr ⟨j,hj,rfl⟩⟩
  unfold AsmCore.Mem.read32
  rw [atByte 0 (by decide),atByte 1 (by decide),atByte 2 (by decide),atByte 3 (by decide)]

-- One abstract host cut. The arguments are fixed by the observed reply
-- and the actual locked row. The caller supplies a disjoint scratch slot.
structure Call (s t : K) (p : U) (a : K) : Prop where
  memory : Frame s p t.mem a.mem
  scratch : Separate s p (a.x 5)
  view : a.x 0 = p
  count : a.w 1 = s.w 1
  live : a.x 2 = t.mem.read64 (slot s ((t.mem.read64 (s.x 5)).toNat - 1))
  wanted : a.x 3 = s.x 4
  row : (a.w 4).toNat = (t.mem.read64 (s.x 5)).toNat - 1
  reply : a.mem.canWrite (a.x 5) 8

theorem project (table : Table owner s p) (acc : Access s) (name : ValidName s)
    (lease : owner.lease (s.x 4).toNat = some b) (done : Done s v t)
    (result : Result s v) :
    (0 < (t.mem.read64 (s.x 5)).toNat ∧ (t.mem.read64 (s.x 5)).toNat ≤ size s) ∧
    ∀ a, Call s t p a → ReaderISA.Allowed a ∧ ReaderISA.pass a ∧
      (ReaderISA.value a).toNat = b.val+1 := by
  obtain ⟨i,hi,rfl,same,value⟩ := present table.toRows name lease result
  have small : i+1 < 2^32 := Nat.lt_of_le_of_lt hi (s.w 1).isLt
  have code := answer done small
  refine ⟨by rw [code]; exact ⟨Nat.succ_pos i,hi⟩,?_⟩
  intro a call
  have row := call.row
  have live := call.live
  rw [code,Nat.add_sub_cancel] at row live
  have id : t.mem.read64 (slot s i) = tag s i := by
    apply read64Same (m:=s.mem)
    intro x hx
    rw [(write done).1]
    exact cell64 _ _ _ _ (table.scratch x ⟨i,hi,.inl hx⟩)
  rw [id,same] at live
  have gate : ReaderISA.pass a := by
    unfold ReaderISA.pass
    rw [live,call.wanted,row,call.count]
    exact ⟨name.2.2,rfl,hi⟩
  have addr : ReaderISA.address a = pin p i := by
    have width : narrow (a.x 4) = uv i := by
      change widen (a.w 4) = _
      rw [←row]
      exact BitVec.eq_of_toNat_eq (by simp [widen,uv])
    rw [ReaderISA.address,call.view,width,BitVec.shiftLeft_eq_mul_twoPow,pin,Nat.mul_comm 4,
        uv,uv,BitVec.ofNat_mul]
    rfl
  have frame : Frame s p s.mem t.mem := by
    rw [(write done).1]
    exact saved _ _ acc.reply table.scratch
  have keep := frame.thenKeep call.memory
  refine ⟨⟨call.reply,?_⟩,gate,?_⟩
  · intro _
    rw [addr,keep.stable.read]
    exact table.readable _ hi
  rw [ReaderISA.value,ite_eq_left gate,ReaderISA.read,addr,pinIntact keep _ hi]
  have smallPin := (s.mem.read32 (pin p i)).isLt
  simp [widen]
  omega

-- Exhibit a valid host cut with arbitrary remaining registers, return
-- address, stack and private writes. This is an interface witness only.
theorem prepare (table : Table owner s p) (name : ValidName s)
    (lease : owner.lease (s.x 4).toNat = some b)
    (done : Done s v t) (result : Result s v)
    (host : K) (memory : Frame s p t.mem host.mem)
    (scratch : U) (away : Separate s p scratch) (wr : host.mem.canWrite scratch 8) :
    ∃ a, Call s t p a ∧ a.sp = host.sp ∧ a.x 30 = host.x 30 ∧ a.mem = host.mem := by
  obtain ⟨i,hi,rfl,_,_⟩ := present table.toRows name lease result
  have small : i+1 < 2^32 := Nat.lt_of_le_of_lt hi (s.w 1).isLt
  have code := answer done small
  let row := (t.mem.read64 (s.x 5)).toNat - 1
  let args := (((((host.set 0 p).set 1 (s.x 1)).set 2 (t.mem.read64 (slot s row))).set 3 (s.x 4)).set 4
    (uv row)).set 5 scratch
  refine ⟨args,⟨memory,away,rfl,rfl,rfl,rfl,?_,wr⟩,rfl,rfl,rfl⟩
  have below : row < 2^32 := by unfold row; rw [code]; omega
  exact (atIndex row below).2

def Ran (base : U) (s t : K) :=
  ∀ q prog, Path prog (s.place q (loc base 0)) (t.place q (s.x 30))

-- Callers can use both linked instances without opening the search
-- invariant or repeating the address and register argument.
theorem readPin (table : Table owner s p) (acc : Access s) (name : ValidName s)
    (lease : owner.lease (s.x 4).toNat = some b)
    (scan : Loaded locate s.mem locatePC) (get : Loaded peek s.mem peekPC) :
    ∃ t, Ran locatePC s t ∧ t.x 0 = 0 ∧
      (0 < (t.mem.read64 (s.x 5)).toNat ∧ (t.mem.read64 (s.x 5)).toNat ≤ size s) ∧
      ∀ a, Call s t p a → ∃ u, Ran peekPC a u ∧ ReaderISA.EndState false a u ∧
        Frame s p s.mem u.mem ∧
        (u.mem.read64 (a.x 5)).toNat = b.val+1 := by
  obtain ⟨v,t,leg,done,res⟩ := located _ acc
  obtain ⟨mem,status,_,link⟩ := write done
  obtain ⟨range,read⟩ := project table acc name lease done res
  refine ⟨t,?_,status,range,?_⟩
  · intro q prog
    rw [←link]
    exact leg q prog locatePC scan
  intro a h
  obtain ⟨ok,_,reply⟩ := read a h
  obtain ⟨u,tail,post⟩ := indexed _ ok
  have keep : Frame s p s.mem t.mem := by
    rw [mem]
    exact saved _ _ acc.reply table.scratch
  refine ⟨u,?_,post,?_,?_⟩
  · intro q prog
    rw [←post.regs 30 (by decide) (by decide) (Or.inl (by decide))]
    exact tail q prog peekPC ((keep.thenKeep h.memory).stable.loaded _ get)
  · rw [post.image]
    exact (keep.thenKeep h.memory).thenKeep (saved _ _ h.reply h.scratch)
  rw [post.image,read64Write,reply]

theorem refuse (table : Table owner s p) (acc : Access s)
    (invalid : ¬ValidName s ∨ owner.lease (s.x 4).toNat = none)
    (scan : Loaded locate s.mem locatePC) :
    ∃ t, Ran locatePC s t ∧ t.x 0 = 0 ∧ t.mem = s.mem.write64 (s.x 5) 0 := by
  obtain ⟨v,t,leg,done,res⟩ := located _ acc
  obtain ⟨mem,status,_,link⟩ := write done
  rw [absent table.toRows invalid res] at mem
  refine ⟨t,?_,status,mem⟩
  intro q prog
  rw [←link]
  exact leg q prog locatePC scan

def after (a : Store n) (later : List (Event n)) := run (step a .acquire) later

-- P supplies the preservation of the bytes. We additionally prove
-- preservation of bank identity and map it to the linked reply.
theorem acquiredPin (a : Store n) (later : List (Event n)) (openStore : a.closed = false)
    (current : a.current = some b) (noRelease : Event.release (a.issued+1) ∉ later)
    (number : (s.x 4).toNat = a.issued+1) (name : ValidName s)
    (table : Table (after a later) s p) (acc : Access s)
    (scan : Loaded locate s.mem locatePC) (get : Loaded peek s.mem peekPC) :
    read (after a later) (s.x 4).toNat = some (a.bank b) ∧
    ∃ t, Ran locatePC s t ∧ t.x 0 = 0 ∧
      (0 < (t.mem.read64 (s.x 5)).toNat ∧ (t.mem.read64 (s.x 5)).toNat ≤ size s) ∧
      ∀ args, Call s t p args → ∃ u, Ran peekPC args u ∧ ReaderISA.EndState false args u ∧
        Frame s p s.mem u.mem ∧
        (u.mem.read64 (args.x 5)).toNat = b.val+1 := by
  obtain ⟨issued,bytes⟩ := acquired a openStore current later
  rw [ite_eq_right noRelease] at bytes
  have lease : (after a later).lease (s.x 4).toNat = some b := by
    rw [number,after,held _ _ _ (Nat.le_of_eq issued.symm) noRelease]
    simp [step,openStore,current]
  exact ⟨by rw [number]; exact bytes,readPin table acc name lease scan get⟩

theorem releasedRow (a : Store n) (later : List (Event n)) (openStore : a.closed = false)
    (current : a.current = some b) (release : Event.release (a.issued+1) ∈ later)
    (number : (s.x 4).toNat = a.issued+1)
    (table : Table (after a later) s p) (acc : Access s)
    (scan : Loaded locate s.mem locatePC) :
    ∃ t, Ran locatePC s t ∧ t.x 0 = 0 ∧ t.mem = s.mem.write64 (s.x 5) 0 := by
  apply refuse table acc _ scan
  right
  obtain ⟨_,bytes⟩ := acquired a openStore current later
  rw [ite_eq_left release] at bytes
  rw [number,after]
  simpa [LaserP.Retention.read] using bytes

-- Even the last byte of a table cell excludes an overlapping reply.
theorem refuseOverlap (i : Nat) (hi : i < size s) (scratch : U)
    (overlap : Within scratch 8 (slot s i + uv 7) ∨ Within scratch 8 (pin p i + uv 3)) :
    ¬Separate s p scratch := by
  intro separate
  rcases overlap with hit | hit
  · exact separate _ ⟨i,hi,.inl ⟨7,by decide,rfl⟩⟩ hit
  exact separate _ ⟨i,hi,.inr ⟨3,by decide,rfl⟩⟩ hit

-- The same active id cannot select two different banks even if
-- their byte strings happen to agree.
theorem uniquePin (table : Rows owner s p) (i j : Nat) (hi : i < size s) (hj : j < size s)
    (live : tag s i ≠ 0) (same : tag s i = tag s j) :
    s.mem.read32 (pin p i) = s.mem.read32 (pin p j) := by
  obtain ⟨x,l,vx⟩ := table.sound i hi live
  obtain ⟨y,r,vy⟩ := table.sound j hj (same ▸ live)
  rw [same,r] at l
  have eq := Option.some.inj l
  apply BitVec.eq_of_toNat_eq
  rw [vx,vy,eq]

#print axioms uniquePin
#print axioms refuseOverlap
#print axioms located
#print axioms indexed
#print axioms present
#print axioms absent
#print axioms project
#print axioms prepare
#print axioms readPin
#print axioms refuse
#print axioms acquiredPin
#print axioms releasedRow
end BankSites
