-- @ref LLP 0049.017.014#chunk-contracts
import SharedPages

namespace InPlace.Relay
open O2.ISA Arm64 ReaderISA ReaderISA.Sample Wires LaserP.Settlement
set_option maxHeartbeats 2300000
set_option maxRecDepth 10000

-- The second boundary has a different signature. A caller presents
-- the slices in reverse order. Only the low halves of lengths are live.
def inputs : Demand := fun i =>
  match i.toNat with
  | 0 => some (.full (.input 2))
  | 1 => some (.word (.input 3))
  | 2 => some (.full (.input 0))
  | 3 => some (.word (.input 1))
  | 8 => none
  | _ => some (.full (.input i))

def ordered (s : K) : K :=
  ⟨⟨fun i => match i.toNat with
           | 0 => s.x 2
           | 1 => s.x 3
           | 2 => s.x 0
           | 3 => s.x 1
           | _ => s.x i⟩,s.sp,s.flags,s.mem⟩

structure Link (outer inner : Split.Caller) (d : Demand) : Prop where
  fits : ∀ w ∈ outer.image, w < 2^32
  routes : Checks outer.code outer.last d
  branch : CorrectAt outer.code outer.last (.b (uv inner.base-loc (uv outer.base) outer.last))

theorem link : Link Split.relay Split.forked inputs :=
  ⟨by decide,by decide,⟨by decide,rfl,by intro h; cases h⟩⟩

theorem site : Fetch Split.relay.code Split.relay.base := by decide

variable {s u : K} {tab : Pins.Table} {i id : Nat} {d : Layout} {t : Arm.S}

theorem enter {c b needs} (h : Link c b needs) (loaded : Loaded c.code s.mem (uv c.base))
    (q : CPU) (prog : Program) :
    ∃ u, Path prog (s.place q (uv c.base)) (u.place q (uv b.base)) ∧
      u.mem = s.mem ∧ u.sp = s.sp ∧ Binds needs s u := by
  obtain ⟨u,path,mem,sp,binds⟩ := checked h.routes s
  exact ⟨u,Split.transfer path h.branch (by rw [mem]; exact id) loaded q prog,mem,sp,binds⟩

theorem loan (grant : Loan tab i id d t (ordered s)) (b : Binds inputs s u)
    (mem : u.mem = s.mem) : Loan tab i id d t u := by
  have w₁ : u.w 1 = s.w 3 := b 1 _ rfl
  have w₃ : u.w 3 = s.w 1 := b 3 _ rfl
  refine ⟨grant.valid,grant.live,(show u.x 4 = s.x 4 from b 4 _ rfl).trans grant.number,
    grant.located,?_,(show u.x 0 = s.x 2 from b 0 _ rfl).trans grant.base,
    (show u.x 2 = s.x 0 from b 2 _ rfl).trans grant.other,?_,?_,
    (show u.x 7 = s.x 7 from b 7 _ rfl).trans grant.out⟩
  · rw [mem]; exact grant.image
  · rw [w₁]; exact grant.l
  rw [w₃]; exact grant.r

theorem framed (b : Binds inputs s u) (a : IndexRead.Code) : Split.Preserved a s u := by
  intro j gt ne _
  apply b j (.full (.input j))
  unfold inputs
  split <;> try first | rfl | omega
  next eq => exact (ne (BitVec.eq_of_toNat_eq eq)).elim

theorem observe (b : Binds inputs s u) (snap : Snapshot) :
    request snap u = request snap s := by
  unfold request Split.logical
  rw [show u.x 4 = s.x 4 from b 4 _ rfl,show u.x 5 = s.x 5 from b 5 _ rfl,
      K.w,show u.x 6 = s.x 6 from b 6 _ rfl]
  rfl

-- Lift a continuation through any checked argument convention that
-- preserves the reader's frame. This rule does not require a payload,
-- a particular table or even a successful read.
theorem through {outer inner a needs replyValue} (route : Link outer inner needs)
    (loaded : Loaded outer.code s.mem (uv outer.base)) (sites : Split.Mapped inner a s.mem)
    (preserve : ∀ u, Binds needs s u → Split.Preserved a s u)
    (body : ∀ u, u.mem = s.mem → Split.Mapped inner a u.mem → Binds needs s u →
      Split.Runs inner a u replyValue) : Split.Runs outer a s replyValue := by
  intro q prog
  obtain ⟨u,first,mem,sp,b⟩ := enter route loaded q prog
  have mapped : Split.Mapped inner a u.mem := by rw [mem]; exact sites
  obtain ⟨final,second,exit⟩ := (body u mem mapped b q prog).1
  have live := preserve u b
  obtain ⟨v,eq,frame,stack,status,store,reply,stable,code,ext⟩ := exit
  have save : Split.Preserved a s v := fun j gt ne ok =>
    (frame j gt ne ok).trans (live j gt ne ok)
  rw [live 30 (by decide) (by decide) (.inl (by decide))] at eq
  rw [live 7 (by decide) (by decide) (.inl (by decide))] at store reply ext
  rw [mem] at store stable ext
  have post : Split.Exit outer a s replyValue q final :=
    ⟨v,eq,save,stack.trans sp,status,store,reply,stable,⟨stable.loaded _ loaded,code.2⟩,ext⟩
  have path := first.join second
  exact ⟨⟨_,path,post⟩,path.reaches (.here post)⟩

-- Invalid credentials need no access to either region.
theorem stale {outer inner a} (route : Link outer inner inputs)
    (front : Split.Front inner a) (reader : Checked a)
    (loaded : Loaded outer.code s.mem (uv outer.base)) (sites : Split.Mapped inner a s.mem)
    (wr : s.mem.canWrite (s.x 7) 8) (bad : s.x 4 = 0 ∨ s.x 4 ≠ s.x 5) :
    Split.Runs outer a s miss := by
  apply through route loaded sites (fun _ b => framed b a)
  intro u mem mapped b
  apply Split.stale front reader mapped
  · rw [mem,show u.x 7 = s.x 7 from b 7 _ rfl]; exact wr
  rw [show u.x 4 = s.x 4 from b 4 _ rfl,show u.x 5 = s.x 5 from b 5 _ rfl]
  exact bad

-- A single path from the outer call through two tail transfers, a
-- read or refusal and the reply store, to the original return address.
-- All three bodies must be installed in the very same memory.
theorem linked {outer inner a snap} (route : Link outer inner inputs)
    (front : Split.Front inner a) (reader : Checked a)
    (loaded : Loaded outer.code s.mem (uv outer.base))
    (sites : Split.Mapped inner a s.mem) (grant : Loan tab i id d t (ordered s))
    (owner : tab.heap.data i = some snap) :
    Will outer a d t s (request snap s) := by
  apply carry (s:=s) grant.image grant.out
  apply through route loaded sites (fun _ b => framed b a)
  intro u mem mapped b
  have contract := (pinned front reader mapped (loan grant b mem) owner).2.2.1
  rw [observe b] at contract
  intro q prog
  obtain ⟨final,path,exit,_⟩ := (contract q prog).1
  exact ⟨⟨_,path,exit⟩,path.reaches (.here exit)⟩

theorem refused {outer inner a snap} (route : Link outer inner inputs)
    (front : Split.Front inner a) (reader : Checked a)
    (loaded : Loaded outer.code s.mem (uv outer.base))
    (sites : Split.Mapped inner a s.mem) (grant : Loan tab i id d t (ordered s))
    (owner : tab.heap.data i = some snap) (gone : (s.x 5).toNat ∉ tab.names i) :
    Will outer a d t s miss := by
  have bad : s.x 4 ≠ s.x 5 := by
    intro eq
    have name : s.x 4 = uv id := grant.number
    obtain ⟨_,limit,bound⟩ := (grant.valid i).2 _ grant.live
    rw [← eq,name,uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)] at gone
    exact gone grant.live
  have run := linked route front reader loaded sites grant owner
  rwa [request,Split.logical,ite_eq_right (fun h => bad h.2)] at run

theorem retained {m : O2.ISA.Mem} (ok : Ready pair t m) (fixed : Stable (memory t) m)
    (published : Published t (memory t)) (rep : Snapshot)
    (want : U) (index : I) :
    let s := ordered (callAt m (seed+1) want index)
    Will Split.relay IndexRead.unfolded pair t s (request (snapshot t) s) := by
  have history := held published rep
  obtain ⟨valid,_,owner,_,_,_,_⟩ := history
  let s := ordered (callAt m (seed+1) want index)
  have eight : 4 * (low 0xffffffff00000008).toNat = 32*1 := by decide
  have grant : Loan (after (snapshot t) rep) 0 (seed+1) pair t (ordered s) := by
    refine ⟨valid,live _ _,rfl,?_,ok,rfl,rfl,eight,eight,rfl⟩
    intro sn h
    rw [Option.some.inj (h.symm.trans owner)]
    rfl
  exact linked link branched Images.separate
    (((same t).next fixed).loaded _ (fun j h => site ⟨j,h⟩))
    ⟨((same t).next fixed).loaded _ (fun j h => alternatives.2.1 ⟨j,h⟩),
     ((same t).next fixed).loaded _ (fun j h => alternatives.2.2 ⟨j,h⟩)⟩ grant owner

#print axioms link
#print axioms site
#print axioms enter
#print axioms loan
#print axioms through
#print axioms stale
#print axioms linked
#print axioms refused
#print axioms retained
end InPlace.Relay
