-- @ref LLP 0049.017.014#chunk-contracts
import Eight

namespace Tiny
open Route Wide ByteLeaf Sweep Stream ScanLaw Locate

def value (b : UInt8) := Route.signedByte (idx b.toNat)

def stop (v : Word) := ShortCode.negative v = true ∨ low v = 34 ∨ low v = 92

theorem byte : ∀ b, stop (value b) ↔ bad b = true := by
  unfold stop
  decide +kernel

structure Live (j : Job) (i : Nat) (s : State) (b : Bank) : Prop extends Job.Base j i s b where
  ptr : s.r 0 = j.data.atByte i
  permit : b.permits = within j.data.a j.data.count
  seen : b.log = j.data.seen i

theorem single {j : Job} {i} (ok : i ≤ j.data.first) (room : i < j.data.count) :
    let c := ByteView.read j.m (j.data.atByte i)
    j.data.block i 1 = [c] ∧ (stop (value c) ↔ i = j.data.first) := by
  have view := Window.suffixView j.view i
  have one : j.data.block i 1 = [ByteView.read j.m (j.data.atByte i)] := by
    unfold Input.block
    have length := List.length_drop (i:=i) (l:=j.data.xs)
    unfold Input.count at room
    cases h : j.data.xs.drop i with
    | nil => rw [h,List.length_nil] at length;omega
    | cons b bs =>
      rw [h] at view
      have eq : ByteView.read j.m (j.data.atByte i) = b := view.1
      rw [eq];rfl
  refine ⟨one,?_⟩
  rw [byte]
  have idx := Input.localIndex ok 1
  rw [one,j.test,List.findIdx_singleton] at idx
  split at idx
  · next h => simp only [h,true_iff];omega
  · next h => simp [h];omega

theorem finish {p} (law : Segments.Empty p) {j : Job} {i s b}
    (base : j.Base i s b) (ok : i = j.data.first) (log : Footprint j.data 64 15 b.log)
    {n : Nat} (time : 2 ≤ n) : j.Finished (ShortCode.run p j.m 72 n s b) :=
  Narrow.empty law base ok time log

theorem loop {p} (law : Segments.Linked p) (g : ShortCode.Linked p)
    {j : Job} {i s b} (h : Live j i s b) (ok : i ≤ j.data.first) (room : i < j.data.count)
    {n : Nat} (time : (j.data.count-i)*10+2 ≤ n) :
    j.Finished (ShortCode.run p j.m 62 n s b) := by
  have limit := j.data.limit
  have guard : b.permits (s.r 0) 1 = true := by
    rw [h.permit,h.ptr];exact Eight.grant j room
  let t := (Reach.readByte j.m s b 3 0).1
  let l := (Reach.readByte j.m s b 3 0).2
  have read (k : Nat) : ShortCode.run p j.m 62 (k+1) s b =
      ShortCode.run p j.m 63 k t l := by
    rw [g.byte,ite_eq_left guard];rfl
  obtain ⟨one,trigger⟩ := single (j:=j) ok room
  have active : stop (t.r 3) ↔ i = j.data.first := by
    change stop (value (ByteView.read j.m (s.r 0))) ↔ _
    rw [h.ptr];exact trigger
  have seen : l.log = j.data.seen (i+1) := by
    rw [←Input.append room,Input.emit,one,visits,visits,←h.seen]
    change Event.read (s.r 0) (ByteView.read j.m (s.r 0)) :: b.log = _
    rw [h.ptr]
  have regs (x : Word) : j.Base i (ShortCode.compare t x) l :=
    ⟨h.regs,h.link,h.original,h.remaining⟩
  have yes (x : Word) (m : Nat) (budget : 2 ≤ m) (found : stop (t.r 3)) :
      j.Finished (ShortCode.run p j.m 72 m (ShortCode.compare t x) l) :=
    finish law.empty (regs x) (active.mp found) (.inl ⟨i+1,by rw [active.mp found];omega,room,by omega,seen⟩) budget
  rw [show n=n-10+3+6+1 by omega,read,g.decide]
  split
  · next a => exact yes _ _ (by omega) (.inl a)
  split
  · next x y => exact yes _ _ (by omega) (.inr (.inl y))
  split
  · next x y z => exact yes _ _ (by omega) (.inr (.inr z))
  next x y z =>
    have passed : i+1 ≤ j.data.first := by
      have no : ¬stop (t.r 3) := by simp only [stop,not_or];exact ⟨x,y,z⟩
      have := mt active.mpr no
      omega
    let u := ShortCode.plus (ShortCode.compare t 92)
    have live : Live j (i+1) u l := by
      refine ⟨⟨h.regs,h.link,h.original,?_⟩,?_,h.permit,seen⟩
      · change s.r 1 - 1 = _
        rw [h.remaining,←show idx 1 = (1 : Word) by rfl,minus (by omega),Nat.sub_sub]
      · change s.r 0 + 1 = _
        rw [h.ptr];exact j.offset i 1
    have last : (ShortCode.compare t 92).r 1 = 1 ↔ i+1 = j.data.count := by
      change s.r 1 = 1 ↔ _
      rw [h.remaining]
      constructor
      · intro eq
        have := j.room
        have w := congrArg BitVec.toNat eq
        rw [small (by omega),show (1 : Word).toNat = 1 by rfl] at w
        omega
      · intro eq; rw [show j.data.count-i=1 by omega];rfl
    rw [g.move]
    split
    · next eq =>
      have := last.mp eq
      exact finish law.empty live.toBase (by omega)
        (.inr (.inl ⟨by omega,by rw [seen,this]⟩)) (by omega)
    · next ne =>
      have := mt last.mpr ne
      exact loop law g live passed (by omega) (by omega)
termination_by j.data.count-i
decreasing_by omega

end Tiny
