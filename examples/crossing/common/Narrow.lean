-- @ref LLP 0049.017.014#chunk-contracts
import Segments

namespace Narrow
open Route Wide ByteLeaf Sweep Stream Locate ScanLaw

theorem found {p : Text} (law : Segments.Found p) {j : Job} {i} {s : State} {b : Bank}
    (base : j.Base i s b) (ok : i ≤ j.data.count)
    (answer : i + ((s.r 3).reverse.clz >>> 2).toNat = j.data.first)
    {n} {post : Log → Prop} (time : 5 ≤ n) (log : post b.log) :
    j.Returns post (Reach.run p j.m 74 n s b) := by
  change j.Returns post (Segments.run _ _ _ _ _ _)
  rw [←Nat.sub_add_cancel time,law]
  refine ⟨_,rfl,congrArg BitVec.toNat base.link,base.regs,?_,log⟩
  change s.r 2 - s.r 1 + ((s.r 3).reverse.clz >>> 2) = _
  rw [base.original,base.remaining,passed ok,←answer]
  rw [idx,idx,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq]

theorem empty {p : Text} (law : Segments.Empty p) {j : Job} {i} {s : State} {b : Bank}
    (base : j.Base i s b) (ok : i = j.data.first)
    {n} {post : Log → Prop} (time : 2 ≤ n) (log : post b.log) :
    j.Returns post (Reach.run p j.m 72 n s b) := by
  change j.Returns post (Segments.run _ _ _ _ _ _)
  rw [←Nat.sub_add_cancel time,law]
  refine ⟨_,rfl,congrArg BitVec.toNat base.link,base.regs,?_,log⟩
  change s.r 2 - s.r 1 = _
  rw [base.original,base.remaining,ok,passed j.data.limit]

theorem advance {j : Job} {i s b} (h : j.Live i s b) {w : Nat}
    (space : i+w ≤ j.data.count) : j.Live (i+w) (Segments.bump s (idx w)) b := by
  refine ⟨⟨h.regs,h.link,h.original,?_⟩,?_,h.permit,h.constants⟩
  · change s.r 1 - idx w = _
    rw [h.remaining,minus (by omega),Nat.sub_sub]
  · change s.r 0 + idx w = _
    rw [h.ptr,j.offset]

def sample (m : Journal.Memory) (s : State) (b : Bank) :=
  Chunks.painted .delegate (fetchQ m b 0 (s.r 0))

def select (s : State) (b : Bank) := s.set 3 (moveD (b.q 1))

theorem compute {p} (linked : Segments.Linked p) {j : Job} {i s b} (h : j.Live i s b)
    (space : i+16 ≤ j.data.count) (n : Nat) :
    Reach.run p j.m 8 (n+8) s b =
      let t := sample j.m s b
      Reach.run p j.m 16 n (select s t) t := by
  have ok : b.permits (s.r 0) 16 = true := by rw [h.permit,h.ptr]; exact j.grant space
  have read (r : Nat) : Segments.run p j.m 8 (r+1) s b =
      Segments.run p j.m 9 r s (fetchQ j.m b 0 (s.r 0)) := by
    rw [linked.read,ite_eq_left ok];rfl
  change Segments.run _ _ _ _ _ _ = _
  rw [read,linked.compute];rfl

theorem block {p} (linked : Segments.Linked p) (j : Job) :
    j.Block p 16 8 19 11 := by
  intro i n x post h ok room hit clear
  rcases x with ⟨s,b⟩
  change j.Live i s b at h
  let t := sample j.m s b
  let u := select s t
  have log : t.log = j.data.emit i 16 b.log := by
    unfold t sample
    rw [h.ptr];exact j.read room b 0
  have eq : u.r 3 = code (j.vec i) := by
    change moveD (shrink (Masks.paint .delegate (b.q 16) (b.q 17) (b.q 18)
      (load j.m (s.r 0)))) = _
    rw [h.constants.1,h.constants.2.1,h.constants.2.2,h.ptr];rfl
  have keep : j.Live i u t :=
    ⟨⟨h.regs,h.link,h.original,h.remaining⟩,h.ptr,h.permit,h.constants⟩
  change j.Returns _ (Reach.run _ _ _ _ s b)
  rw [compute linked h room (n+72)]
  change j.Returns _ (Segments.run p j.m 16 (n+71+1) u t)
  rw [linked.test]
  by_cases z : code (j.vec i) = 0
  · rw [ite_eq_right (by simp [eq,z])]
    rw [linked.move]
    exact clear (Segments.bump u 16,t) (advance keep room) log ((j.mask room ok).mp z)
  · rw [ite_eq_left (by simp [eq];exact z)]
    have taken := mt (j.mask room ok).mpr z
    exact found linked.found keep.toBase (by omega) (by rw [eq];exact j.taken room ok z)
      (by omega) (log.symm ▸ hit (by omega))

end Narrow
