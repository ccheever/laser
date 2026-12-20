-- @ref LLP 0049.017.014#chunk-contracts
import ShortCode

namespace Eight
open Route Wide ByteLeaf Stream Sweep ScanLaw LowMask

theorem grant (j : Job) {i w} (space : i+w ≤ j.data.count) :
    within j.data.a j.data.count (j.data.atByte i) w = true := by
  have h : j.data.a.toNat + j.data.count < 2^64 := j.data.range
  have addr : (j.data.atByte i).toNat = j.data.a.toNat+i := by
    rw [Input.atByte,BitVec.toNat_add,small (by omega),Nat.mod_eq_of_lt (by omega)]
  simp only [within,addr,Bool.and_eq_true,decide_eq_true_eq];omega

def kit (m : Journal.Memory) (s : State) (b : Bank) :=
  Chunks.painted .delegate (Reach.readD m b 0 (s.r 0))

theorem scan {p} (law : Segments.Linked p) (g : ShortCode.Linked p)
    {j : Job} {i s b} (h : j.Live i s b) (ok : i ≤ j.data.first)
    (room : i+8 ≤ j.data.count) {n : Nat} (time : 14 ≤ n)
    (hit : j.data.first < i+8 → Footprint j.data 64 15 (j.data.emit i 8 b.log))
    (next : ∀ u t, j.Live i u t → t.log = j.data.emit i 8 b.log → i+8 ≤ j.data.first →
      j.Finished (ShortCode.run p j.m 97 (n-9) u t)) :
    j.Finished (ShortCode.run p j.m 88 n s b) := by
  have guard : b.permits (s.r 0) 8 = true := by rw [h.permit,h.ptr]; exact grant j room
  have read (r : Nat) : ShortCode.run p j.m 88 (r+1) s b =
      ShortCode.run p j.m 89 r s (Reach.readD j.m b 0 (s.r 0)) := by
    rw [g.read,ite_eq_left guard];rfl
  let t := kit j.m s b
  let u := s.set 3 (low (moveD (t.q 1)))
  have keep : j.Live i u t :=
    ⟨⟨h.regs,h.link,h.original,h.remaining⟩,h.ptr,h.permit,h.constants⟩
  have eq : u.r 3 = low (Locate.code (lane8 j i)) := by
    change low (moveD (shrink (Masks.paint .delegate (b.q 16) (b.q 17) (b.q 18)
      (Reach.half j.m (s.r 0))))) = _
    rw [h.constants.1,h.constants.2.1,h.constants.2.2,h.ptr];rfl
  have log : t.log = j.data.emit i 8 b.log := by
    change visits (s.r 0) ((List.ofFn (Reach.half j.m (s.r 0))).take 8) b.log = _
    rw [h.ptr,show (List.ofFn (Reach.half j.m (j.data.atByte i))).take 8 = _ from window room];rfl
  have lowEq : low (u.r 3) = u.r 3 := by rw [eq];simp [low]
  rw [show n=n-9+1+7+1 by omega,read,g.compute]
  change j.Finished (ShortCode.run p j.m 96 (n-9+1) u t)
  rw [g.test,lowEq]
  by_cases z : u.r 3 = 0
  · rw [ite_eq_right (by simp [z])]
    exact next u t keep log ((quiet ok room).mp (eq.symm.trans z))
  rw [ite_eq_left (by simp;exact z)]
  have nz : low (Locate.code (lane8 j i)) ≠ 0 := by rw [←eq];exact z
  have found := Nat.lt_of_not_ge (mt (quiet ok room).mpr nz)
  apply Narrow.found law.found keep.toBase (by omega) _ (by omega) (log.symm ▸ hit found)
  have pos := LowMask.index ok room
  have lt := visible nz
  rw [Locate.position z,eq,small (by omega)];omega

theorem finish {p} (g : ShortCode.Linked p) {j : Job} {i s b}
    (h : j.Live i s b) (final : i+8 = j.data.count) (le : i+8 ≤ j.data.first)
    (log : Footprint j.data 64 15 b.log) {n : Nat} (time : 4 ≤ n) :
    j.Finished (ShortCode.run p j.m 97 n s b) := by
  have left : s.r 1 = 8 := by
    rw [h.remaining,show j.data.count-i = 8 by omega];rfl
  have := j.data.limit
  rw [show n=n-4+2+2 by omega,g.last,ite_eq_left left,g.finish]
  refine ⟨_,rfl,congrArg BitVec.toNat h.link,h.regs,?_,log⟩
  change s.r 2 = _
  rw [h.original,show j.data.count = j.data.first by omega]

theorem beginScan {p} (law : Segments.Linked p) (g : ShortCode.Linked p)
    {j : Job} {s b} (h : j.Live 0 s b) (empty : b.log = [])
    (big : 8 ≤ j.data.count) (short : j.data.count < 16) {n : Nat} (time : 32 ≤ n) :
    j.Finished (ShortCode.run p j.m 88 n s b) := by
  have emit : j.data.emit 0 8 b.log = j.data.seen 8 := by
    rw [empty]; exact Input.append (i:=0) (w:=8) (by omega)
  apply scan law g h (by omega) (by omega) (by omega)
  · intro hit
    exact .inl ⟨8,hit,big,by omega,emit⟩
  intro t l keep log le
  have done := log.trans emit
  have lim := j.data.limit
  by_cases stop : j.data.count = 8
  · exact finish g keep (by omega) le
      (.inr (.inl ⟨by omega,by rw [done,stop]⟩)) (by omega)
  have different : t.r 1 ≠ 8 := by
    rw [keep.remaining];intro eq
    have x := congrArg BitVec.toNat eq
    rw [small (by omega),show (8 : Word).toNat = 8 by rfl] at x
    omega
  rw [show n-9=n-15+4+2 by omega,g.last,ite_eq_right different,g.reset]
  let r := j.data.count-8
  let u := Segments.reset (ShortCode.flag t) 8
  have ready : j.Live r u l := by
    refine ⟨⟨keep.regs,keep.link,keep.original,?_⟩,?_,keep.permit,keep.constants⟩
    · rw [show j.data.count-r=8 by unfold r;omega];rfl
    · change t.r 0 + t.r 1 - 8 = _
      rw [keep.ptr,keep.remaining,j.offset]
      have x : idx r = idx (0+(j.data.count-0)) - 8 := by
        rw [Nat.zero_add,Nat.sub_zero,←show idx 8 = (8 : Word) by rfl,Stream.minus big]
      unfold Input.atByte
      rw [x,BitVec.sub_eq_add_neg,BitVec.sub_eq_add_neg,BitVec.add_assoc]
  have span : r+8 = j.data.count := Nat.sub_add_cancel big
  have paid : Footprint j.data 64 15 (j.data.emit r 8 l.log) :=
    .inr (.inr ⟨8,r,by omega,by omega,by omega,by omega,by omega,
      by rw [done,show j.data.count-r=8 by omega]⟩)
  apply scan law g ready (by omega) (by omega) (by omega) (fun _ => paid)
  intro v k live reads clear
  exact finish g live span clear (reads.symm ▸ paid) (by omega)

end Eight
