-- @ref LLP 0049.017.014#chunk-contracts
import Window

-- A schedule-independent accounting rule. A probe pays for its
-- entire footprint on the hit path, including any repeated visits.
namespace Sweep
open Route ScanLaw ByteLeaf
structure Input where
  a : Word
  xs : List UInt8
  test : UInt8 → Bool
  range : a.toNat + xs.length < 2^64

namespace Input
def count (d : Input) := d.xs.length
def first (d : Input) := d.xs.findIdx d.test
def atByte (d : Input) (i : Nat) := d.a + idx i
def block (d : Input) (i w : Nat) := (d.xs.drop i).take w
def emit (d : Input) (i w : Nat) (l : Log) := visits (d.atByte i) (d.block i w) l
def seen (d : Input) (n : Nat) := visits d.a (d.xs.take n) []

theorem limit (d : Input) : d.first ≤ d.count := List.findIdx_le_length
theorem length {d : Input} {i w} (h : i+w ≤ d.count) : (d.block i w).length = w := by
  simp only [block,List.length_take,List.length_drop]
  unfold count at h;omega

theorem cut (xs : List UInt8) (i j : Nat) :
    xs.take (i+j) = xs.take i ++ (xs.drop i).take j := by
  have h := List.take_append_drop i (xs.take (i+j))
  rw [List.take_take,Nat.min_eq_left (by omega),List.drop_take,Nat.add_sub_cancel_left] at h
  exact h.symm

theorem append {d : Input} {i w} (h : i+w ≤ d.count) :
    d.emit i w (d.seen i) = d.seen (i+w) := by
  have id : d.xs.take (i+w) = d.xs.take i ++ d.block i w := cut _ _ _
  unfold emit seen atByte
  rw [id,Window.join,List.length_take,Nat.min_eq_left (by unfold count at h;omega)]

theorem pieces (d : Input) (i x y : Nat) :
    d.block i (x+y) = d.block i x ++ d.block (i+x) y := by
  unfold block
  rw [←List.drop_drop,cut]

theorem join {d : Input} {i x y} (h : i+(x+y) ≤ d.count) (l : Log) :
    d.emit i (x+y) l = d.emit (i+x) y (d.emit i x l) := by
  unfold emit atByte
  rw [pieces,Window.join,length (by omega),Window.shift]

theorem localIndex {d : Input} {i} (ok : i ≤ d.first) (w : Nat) :
    (d.block i w).findIdx d.test = min w (d.first-i) := by
  have h : (d.xs.take i).findIdx d.test = i := by
    exact List.findIdx_take.trans (Nat.min_eq_left ok)
  have a : (d.xs.take i).length = i := List.length_take.trans
    (Nat.min_eq_left (Nat.le_trans ok d.limit))
  have e := List.findIdx_append (l₁:=d.xs.take i) (l₂:=d.xs.drop i) (p:=d.test)
  rw [List.take_append_drop,h,a,ite_eq_right (by omega)] at e
  rw [block,List.findIdx_take,first,e,Nat.add_sub_cancel]

end Input

-- Exactly the contiguous visits through the stop, or that trace
-- extended by one final, overlapping, in-bounds read. The repeated
-- window starts no later than the first unseen byte.
def Footprint (d : Input) (width overlap : Nat) (l : Log) :=
  (∃ e, d.first < e ∧ e ≤ d.count ∧ e ≤ d.first+width ∧ l = d.seen e) ∨
  (d.first = d.count ∧ l = d.seen d.count) ∨
  (∃ c i, c ≤ d.first ∧ i ≤ c ∧ c < d.count ∧ c-i ≤ overlap ∧
    d.count-i ≤ width ∧ l = d.emit i (d.count-i) (d.seen c))

theorem cost {d width overlap l} (ok : Footprint d width overlap l) :
    min d.count (d.first+1) ≤ l.length ∧ l.length ≤ d.count+overlap ∧ l.length ≤ d.first+width := by
  have := d.limit
  have before (i : Nat) (hi : i ≤ d.count) : (d.seen i).length = i := by
    unfold Input.count at hi
    rw [Input.seen,Window.price,List.length_take,Nat.min_eq_left hi];rfl
  rcases ok with ⟨e,_,le,_,rfl⟩|⟨_,rfl⟩|⟨c,i,_,_,_,_,_,rfl⟩
  · rw [before _ le];omega
  · rw [before _ (Nat.le_refl _)];omega
  · rw [Input.emit,Window.price,Input.length (by omega),before c (by omega)];omega

-- The control proof works with arbitrary entry and exit predicates.
-- A step discharges the hit itself, or transfers unchanged obligations
-- with width more bytes read. The caller chooses the next schedule.
def Probe {σ : Type} (d : Input) (width : Nat)
    (live : Nat → σ → Prop) (log : σ → Log)
    (here next : Nat → σ → (Log → Prop) → Prop) :=
  ∀ i n s post, live i s → i ≤ d.first → i+width ≤ d.count →
    (d.first < i+width → post (d.emit i width (log s))) →
    (∀ t, live (i+width) t → log t = d.emit i width (log s) →
       i+width ≤ d.first → next n t post) →
    here n s post

-- A single continuation rule for every advancing, non-overlapping width.
theorem advance {σ : Type} {d w live log here next}
    (step : Probe (σ:=σ) d w live log here next)
    {bound overlap i n s} (max : w ≤ bound) (inv : live i s)
    (start : log s = d.seen i) (ok : i ≤ d.first) (room : i+w ≤ d.count)
    (rest : ∀ t, live (i+w) t → log t = d.seen (i+w) →
      i+w ≤ d.first → next n t (Footprint d bound overlap)) :
    here n s (Footprint d bound overlap) := by
  apply step i n s _ inv ok room
  · intro hit
    exact .inl ⟨_,hit,room,by omega,by rw [start,Input.append room]⟩
  intro t h l
  rw [start,Input.append room] at l
  exact rest t h l

-- A reread is legal only as a final window, with bounded overlap.
theorem last {σ : Type} {d w live log here next}
    (step : Probe (σ:=σ) d w live log here next)
    {bound overlap i n s c} (max : w ≤ bound) (inv : live i s)
    (start : log s = d.seen c) (ok : c ≤ d.first) (finish : i+w = d.count)
    (rewind : i ≤ c) (credit : c-i ≤ overlap) (fresh : c < d.count)
    (rest : ∀ t, live (i+w) t → Footprint d bound overlap (log t) →
      d.count = d.first → next n t (Footprint d bound overlap)) :
    here n s (Footprint d bound overlap) := by
  have license : Footprint d bound overlap (d.emit i w (log s)) :=
    .inr (.inr ⟨c,i,ok,rewind,fresh,credit,by omega,by rw [start,←finish,Nat.add_sub_cancel_left]⟩)
  apply step i n s _ inv (by omega) (by omega) (fun _ => license)
  intro t h l le
  have := d.limit
  exact rest t h (l.symm ▸ license) (by omega)

end Sweep
