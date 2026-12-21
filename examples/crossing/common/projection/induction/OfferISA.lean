-- @ref LLP 0049.017.014#chunk-contracts
import PairLayout
import Retry

namespace StageISA.Example
open O2.ISA Arm.Instance Arm.Forward LaserP.Settlement
set_option maxHeartbeats 2200000

def value (l r a b : Staging.Image) (src : Publication.Pair) (cap : Nat) (proposal : Option Publication.Pair) :=
  let m := image l r src
  Sent a b (left m) (right m cap) 1 proposal

variable {l r a b : Staging.Image} {src : Publication.Pair}

-- Both destination tails contain spare bytes. Also retry directly on
-- the memory produced by a late rejection, without replaying call one.
theorem submit (one : Checked a) (two : Checked b) (i : Fetch l r a) (j : Fetch l r b)
    (hi : src.incoming.size = 32) (ha : src.across.size = 32) :
    let m := image l r src
    value l r a b src 8 (some src) ∧ value l r a b src 7 none ∧
      Retry a b (left m) (right m 7) (right m 8) src OneRow.old := by
  let m := image l r src
  have loaned (cap : Nat) (ok : cap = 7 ∨ cap = 8) :=
    loan (l:=l) (r:=r) hi ha cap ok
  have run (cap : Nat) (ok : cap = 7 ∨ cap = 8) :=
    pair (n:=1) one two (represents m) (loaned cap ok) (grants i j cap).1
      (fun _ => ⟨rfl,(grants i j cap).2⟩) hi ha
  have good : accept (left m) ∧ accept (right m 8) := by
    dsimp only [accept,len,left,right,entry,K.x,Arm64.RegFile.read]; decide
  have short : ¬accept (right m 7) := by
    dsimp only [accept,len,right,entry,K.x,Arm64.RegFile.read]; decide
  have success := run 8 (.inr rfl)
  rw [ite_eq_left good] at success
  have stop := run 7 (.inl rfl)
  rw [ite_eq_right (fun h => short h.2)] at stop
  have ready := (loaned 8 (.inr rfl)).ready ⟨good.1,good.2⟩
  have first : Available a (left m) src.incoming.size := by rw [hi]; exact (grants i j 8).1
  have second (cap) : Available b (right m cap) src.across.size := by
    rw [ha]; exact (grants i j cap).2
  exact ⟨success,stop,retry (v:=⟨octets m,[]⟩) one two (represents m) ready first
    (second 8) (second 7) rfl rfl rfl short⟩

-- Feed an arbitrary CPU-derived proposal to P. Equality below is about
-- the value before the policy decides, as well as the visible transition.
def offered (passes : Nat) (p : Publication.Pair) : Receipt.Offer :=
  ⟨9,⟨0,passes⟩,some Arm.Instance.answer,p⟩

def send (passes : Nat) (slot : Slot) (sent : Option Publication.Pair) :=
  Attempt.commit (Receipt.check OneRow.keys) slot
    (fun p => Receipt.reply OneRow.prev OneRow.keys (offered passes p)) sent

def newer := {OneRow.retained with latest := 10}

def End (l r a b : Staging.Image) :=
  ∃ t, Arm.Reaches Arm.image 0x9d4 s 0xfa0 t ∧ Arm.Graph.Solved q s 24576 28672 t ∧
    let src := arrays t 24576 28672 1
    let m := image l r src
    value l r a b src 8 (some src) ∧ value l r a b src 7 none ∧
    Retry a b (left m) (right m 7) (right m 8) src OneRow.old ∧
    (∀ p, value l r a b src 8 p →
      (send (t.r 24) OneRow.retained p).current =
        ⟨9,8,t.r 24,Receipt.pack src⟩ ∧
      DeliveryLaw.Accepted OneRow.keys OneRow.prev OneRow.retained (offered (t.r 24) src) src ∧
      send (t.r 24) newer p = newer) ∧
    (∀ p, value l r a b src 7 p → ∀ slot, send (t.r 24) slot p = slot)

theorem linked (one : Checked a) (two : Checked b) (i : Fetch l r a) (j : Fetch l r b) :
    End l r a b := by
  obtain ⟨t,path,solved,go⟩ := originalReceipt q s 24576 28672 valid wf (by decide) Arm.Instance.start outputs
  obtain ⟨hi,ha⟩ := sizes t 24576 28672 1
  obtain ⟨hit,miss,again⟩ := submit one two i j hi ha
  refine ⟨t,path,solved,hit,miss,again,?_,?_⟩
  · intro p live
    rw [Sent.unique live hit]
    let src := arrays t 24576 28672 1
    let r := offered (t.r 24) src
    have result (slot : Slot) := go OneRow.keys OneRow.prev slot 9 [q.p] []
      (some Arm.Instance.answer) 0 src OneRow.decoded rfl rfl
    have yes := (result OneRow.retained).mpr ⟨rfl,OneRow.shown,rfl,rfl,by decide⟩
    obtain ⟨ok,latest,pending⟩ :=
      (Receipt.decision OneRow.keys OneRow.prev OneRow.retained r).mp yes
    have ack := fun later => Receipt.recover OneRow.keys OneRow.prev OneRow.retained r
      later ok latest pending
    exact ⟨(ack OneRow.prev).1,⟨(ack OneRow.prev).1,fun later => (ack later).2⟩,
      ite_eq_right (fun h => (by decide : 9 ≠ 10) ((result newer).mp h).2.2.2.1)⟩
  intro p stopped slot
  rw [Sent.unique stopped miss]
  rfl

end StageISA.Example
