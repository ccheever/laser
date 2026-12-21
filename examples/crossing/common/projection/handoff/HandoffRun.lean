-- @ref LLP 0049.017.014#chunk-contracts
import HandoffRead

namespace Handoff
open Arm Arm.Graph LaserP.Settlement
set_option maxHeartbeats 3200000
set_option maxRecDepth 14000

def Delivered (q : Plan) (b : Batch q) (s : S) :=
  let d := rows q.pcs.length
  ∃ t, Observation.Returned q s t d.x d.y ∧ Sent b t d.x d.y ∧
    Granted b t d.x d.y ∧ Reads q b t (snap b t d.x d.y)

variable {p : Decode.Input} {pcs : List Nat}

theorem joined (pre : Trial.preflight p = some pcs) (b : Batch (Trial.plan p pcs)) :
    Delivered (Trial.plan p pcs) b (Trial.entry p pcs none) := by
  obtain ⟨t,h⟩ := Trial.guaranteed pre
  have sent := send b h
  have g := grant b sent
  exact ⟨t,h,sent,g,consume g (validRowCount pre).2⟩

-- An accepted execution of either evaluator yields the very same offer
-- and byte view as the proof above, even if dead registers differ.
theorem replay (pre : Trial.preflight p = some pcs) (b : Batch (Trial.plan p pcs))
    {t : S} (out : Observation.Returned (Trial.plan p pcs) (Trial.entry p pcs none)
      t Trial.inc (Trial.inc+pcs.length*32))
    {linear : Bool} {sample : Trial.Sample} (ran : Trial.check p linear none = some sample)
    (accepted : sample.accepted) :
    let d := rows pcs.length
    let u := sample.result.state
    offer b u d.x d.y = offer b t d.x d.y ∧ viewAt u pcs.length = viewAt t pcs.length := by
  obtain ⟨mem,count⟩ := Trial.agrees pre out ran accepted
  intro d u
  have same : (⟨u.r,u.m⟩ : S) = ⟨u.r,t.m⟩ := by rw [show u.m = t.m from mem]
  change offer b ⟨u.r,u.m⟩ d.x d.y = _ ∧ viewAt ⟨u.r,u.m⟩ _ = _
  rw [same]
  unfold offer
  rw [show (⟨u.r,t.m⟩ : S).r 0 = t.r 0 from count]
  exact ⟨rfl,rfl⟩

def demo : Batch (Trial.plan Instance.q.p [0]) :=
  ⟨OneRow.keys,OneRow.prev,some Instance.answer,[Instance.q.p],[],OneRow.decoded,rfl,rfl,OneRow.shown⟩

theorem highBit : Delivered (Trial.plan Instance.q.p [0]) demo (Trial.entry Instance.q.p [0] none) :=
  joined (by decide +kernel) demo


open O2.ISA InPlace ReaderISA ReaderISA.Sample in
theorem equalReads {q : Plan} {b : Batch q} {t : S} {sn : Snapshot}
    (reads : Reads q b t sn) (replacement : Snapshot)
    {map : Places} (assigned : map 0 = place (rows q.pcs.length)) (i j : I) (cpu : CPU) (prog : Program) :
    let d := rows q.pcs.length
    let m := viewAt t q.pcs.length
    ∃ u v w,
      Turn d t m (uv (seed+1)) i (expected d sn m i) cpu prog u ∧
      Turn d t u.mem (uv seed) j miss u prog v ∧
      Turn d t v.mem (uv (seed+1)) i (expected d sn v.mem i) v prog w ∧
      u.mem.read64 d.out = w.mem.read64 d.out ∧ v.mem.read64 d.out = miss := by
  intro d m
  obtain ⟨u,v,w,a,c,e⟩ := again reads replacement assigned i j i cpu prog
  refine ⟨u,v,w,a,c,e,?_⟩
  obtain ⟨_,rfl,_,_,_,_,ha,_⟩ := a.2.1
  obtain ⟨_,rfl,_,_,_,_,hc,_⟩ := c.2.1
  obtain ⟨_,rfl,_,_,_,_,he,_⟩ := e.2.1
  exact ⟨ha.trans he.symm,hc⟩

-- Host obligation at the next site. Incidental writes outside these
-- regions are allowed. No equality of register files is assumed.
def Preserves (n : Nat) (t z : S) :=
  ∀ a, a = (rows n).x ∨ a = (rows n).y →
    ∀ i, i < 32*n → byteOf z a i = byteOf t a i

theorem disagree {n : Nat} {t z : S} {i : Nat} (hi : i < 32*n)
    (changed : byteOf z (rows n).y i ≠ byteOf t (rows n).y i) : ¬Preserves n t z :=
  fun h => changed (h _ (.inr rfl) i hi)

theorem sameView {n : Nat} {t z : S} (h : Preserves n t z) : viewAt z n = viewAt t n := by
  unfold viewAt
  congr 1
  funext a
  dsimp only
  split
  · rfl
  split
  · rfl
  split
  · split
    · rw [h Trial.inc (.inl rfl) _ (by omega)]
    · rw [h (Trial.inc+n*32) (.inr rfl) _ (by omega)]
  · rfl

-- This models the Rust handoff explicitly. To use it at a real site,
-- supply the preserved ranges, flags and actual allocation assignment.
open O2.ISA InPlace ReaderISA ReaderISA.Sample in
theorem cross (pre : Trial.preflight p = some pcs) (b : Batch (Trial.plan p pcs))
    {t z : S} (out : Observation.Returned (Trial.plan p pcs) (Trial.entry p pcs none)
      t Trial.inc (Trial.inc+pcs.length*32))
    (hold : Preserves pcs.length t z)
    (args : ∀ i, i < 4 → u32 (z.r i) = OwnerGate.arg gateArgs i) :
    let d := rows pcs.length
    let sn := snap b t d.x d.y
    ∃ u, Reaches Native.program gateSite z (Native.branch 1) u ∧
      u32 (u.r 0) = 1 ∧ u.m = z.m ∧ viewAt u pcs.length = viewAt t pcs.length ∧
      ∀ tab actions, Pins.Path (startAt sn) actions tab →
      ∀ id, id ∈ tab.names 0 → ∀ map : Places, map 0 = place d →
      ∀ e, Allowed tab map id (place e) → e.out = d.out →
        Read e t (viewAt u pcs.length) id sn := by
  intro d sn
  have g := grant b (send b out)
  obtain ⟨u,path,code,mem⟩ := g.1 z args
  have eq : viewAt u pcs.length = viewAt t pcs.length := by
    apply sameView
    intro a h i hi
    rw [byteOf,mem]
    exact hold a h i hi
  refine ⟨u,path,code,mem,eq,?_⟩
  intro tab actions history id member map assigned e auth reply
  have loc : place e = place d := ((retain g history member map).2.2.2.2 _).mp auth |>.trans assigned
  have fixed : e = d := by
    obtain ⟨x,y,n⟩ := Span.mk.inj loc
    change Layout.mk e.x e.y e.n e.out = Layout.mk d.x d.y d.n d.out
    rw [x,y,n,reply]
  subst e
  rw [eq]
  exact useAt g history member assigned auth (Handoff.ready _ (validRowCount pre).2) loaded

open ReaderISA O2.ISA in
theorem replyInside {n : Nat} (pos : 0 < n) (t : S) (m : O2.ISA.Mem) :
    ¬InPlace.Ready {rows n with out := uv (rows n).y} t m := by
  intro ok
  have bad := ok.isolated (rows n).y (.inr rfl) 0 (by change 0 < 32*n; omega)
  exact bad ⟨0,by decide,by rw [Nat.add_zero]; exact (BitVec.add_zero _).symm⟩

#print axioms equalReads
#print axioms disagree
#print axioms sameView
#print axioms cross
#print axioms replyInside
#print axioms joined
#print axioms replay
#print axioms highBit
end Handoff
