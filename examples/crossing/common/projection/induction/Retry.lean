-- @ref LLP 0049.017.014#chunk-contracts
import StagePair

namespace StageISA
open O2.ISA
set_option maxHeartbeats 1600000

-- A late refusal writes the reply. The subsequent caller must retain
-- the first result and prove both second-call views are still initialized.
def reset (s : Route.State) (v : Octets.View) := Octets.write (s.r 4) 0 v

theorem saved {s : Route.State} {v : Octets.View} {p : U} {n i : Nat}
    (ok : (s.r 4).toNat + 8 < 2^64) (apart : Octets.Apart p.toNat n (s.r 4).toNat 8)
    (lt : i < n) : (reset s v).mem (p.toNat+i) = v.mem (p.toNat+i) := by
  unfold Octets.Apart at apart
  exact Octets.left _ _ _ (Nat.le_of_lt ok) (by omega)

theorem again {s v data old} (g : Staging.Grant s v data old) :
    Staging.Grant s (reset s v) data old := by
  refine {g with source := ?_,dest := ?_}
  · intro i hi
    exact (saved g.reply g.keepSrc hi).trans (g.source i hi)
  intro i hi
  exact (saved g.reply g.keepDst hi).trans (g.dest i hi)

variable {a b : Staging.Image} {x y z : K} {v : Octets.View} {src old : Publication.Pair}

def retried (a b : Staging.Image) (x y : Route.State) (v : Octets.View) :=
  Staging.output b y (reset y (Staging.output a x v))

theorem readAfter {x y} (a b : Staging.Image) (h : Twin.Ready x y v src old) :
    Twin.readBack x y old (retried a b x y v) = src.install old := by
  have post := Twin.after a h
  have g := again post
  have first : Staging.bytes (Staging.output b y (reset y (Staging.output a x v))).mem
      (x.r 2) old.incoming.size =
        Staging.bytes (Staging.output a x v).mem (x.r 2) old.incoming.size := by
    unfold Staging.bytes
    congr 2
    funext i
    rw [Twin.away b g h.retain i.isLt]
    exact saved post.reply h.retain.2 i.isLt
  rw [Twin.readBack,retried,first,Staging.copiedBytes a h.first,Staging.copiedBytes b g]
  rfl

def Retry (a b : Staging.Image) (x z y : K) (src old : Publication.Pair) :=
  ∃ t u w, Observed a x t 1 ∧ Observed b (resume z t) u 0 ∧ Observed b (resume y u) w 1 ∧
    w.mem.canRead (x.x 2) src.incoming.size ∧ w.mem.canRead (y.x 2) src.across.size ∧
    Twin.readBack (regs x) (regs y) old ⟨octets w.mem,[]⟩ = src.install old

theorem retry (one : Checked a) (two : Checked b) (r : Represents x.mem v.mem)
    (ready : Twin.Ready (regs x) (regs y) v src old) (first : Available a x src.incoming.size)
    (second : Available b y src.across.size) (short : Available b z src.across.size)
    (xy : x.mem = y.mem) (xz : x.mem = z.mem) (slot : z.x 4 = y.x 4) (bad : ¬accept z) :
    Retry a b x z y src old := by
  obtain ⟨t,l⟩ := installed one first.rights first.code
  have stop := short.resume xz l
  obtain ⟨u,reject⟩ := installed two stop.rights stop.code
  have after := (second.resume xy l).resume (x:=resume z t) rfl reject
  obtain ⟨w,d⟩ := installed two after.rights after.code
  have h := Twin.after a ready
  have m := (success ready.first r l).1
  have miss : ¬ accept (resume z t) := bad
  have updated : Represents u.mem (reset (regs y) (Staging.output a (regs x) v)).mem := by
    rw [reject.1.1.image,buffer,answer,ite_eq_right miss,ite_eq_right miss]
    change Represents (t.mem.write64 (z.x 4) 0) _
    rw [slot]
    exact m.write _ _ (Nat.le_of_lt h.reply)
  have endMem := (success (x:=resume y u) (again h) updated d).1
  have live := l.1.1.fixed.next (reject.1.1.fixed.next d.1.1.fixed)
  have read := (d.1.1.fixed.read _ _).trans (after.read h.length)
  refine ⟨t,u,w,?_,?_,?_,(live.read _ _).trans (first.read ready.first.length),read,?_⟩
  · have e := observe first l
    rwa [answer,ite_eq_left (show accept x from ready.first.length)] at e
  · have e := observe stop reject
    rwa [answer,ite_eq_right miss] at e
  · have e := observe after d
    rwa [answer,ite_eq_left (show accept (resume (resume y t) u) from h.length)] at e
  rw [← readAfter a b ready]
  unfold Twin.readBack
  exact congr (congrArg Publication.Pair.mk ((represents w.mem).bytes endMem _ _ ready.first.space))
    ((represents w.mem).bytes endMem _ _ ready.second.space)

end StageISA
