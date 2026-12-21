-- @ref LLP 0049.017.014#chunk-contracts
import GrantBytes
import PublishLink
import Settlement

namespace Twin
open Octets Staging Route
set_option maxHeartbeats 1200000

-- One byte address space across both calls. The same result slot
-- can be reused after checking the first return. A grant covers
-- the complete view, including a short suffix not passed to K.
def Clears (s : State) (limit : Nat) (p : Word) (n : Nat) :=
  Apart p.toNat n (s.r 2).toNat limit ∧ Apart p.toNat n (s.r 4).toNat 8

structure Loan (x y : State) (v : View) (src old : Publication.Pair) : Prop where
  first : Storage x v src.incoming old.incoming
  second : Storage y v src.across old.across
  input : Clears x old.incoming.size (y.r 0) src.across.size
  dest : Clears x old.incoming.size (y.r 2) old.across.size
  retain : Clears y old.across.size (x.r 2) old.incoming.size
  protect : Clears y old.across.size (x.r 0) src.incoming.size

structure Ready (x y : State) (v : View) (src old : Publication.Pair) : Prop where
  first : Grant x v src.incoming old.incoming
  second : Grant y v src.across old.across
  input : Clears x old.incoming.size (y.r 0) src.across.size
  dest : Clears x old.incoming.size (y.r 2) old.across.size
  retain : Clears y old.across.size (x.r 2) old.incoming.size
  protect : Clears y old.across.size (x.r 0) src.incoming.size

variable {x y : State} {v : View} {src old : Publication.Pair} {a b : Staging.Image}

theorem Loan.ready (h : Loan x y v src old) (ok : accepts x ∧ accepts y) :
    Ready x y v src old :=
  ⟨⟨h.first,ok.1⟩,⟨h.second,ok.2⟩,h.input,h.dest,h.retain,h.protect⟩

theorem away (a : Image) {u d : ByteArray} {s : State} {p : Word} {n i : Nat}
    (g : Grant s v u d) (h : Clears s d.size p n) (lt : i < n) :
    (output a s v).mem (p.toNat+i) = v.mem (p.toNat+i) := by
  have := g.span.2
  unfold Clears Apart at h
  rw [effect a g _ (by omega),ite_eq_right (by omega)]

theorem after (a : Image) (h : Ready x y v src old) :
    Grant y (output a x v) src.across old.across := by
  refine {h.second with source := ?_, dest := ?_}
  · intro i hi
    rw [away a h.first h.input hi,h.second.source _ hi]
  intro i hi
  rw [away a h.first h.dest hi,h.second.dest _ hi]

def readBack (x y : State) (old : Publication.Pair) (w : View) : Publication.Pair :=
  ⟨Staging.bytes w.mem (x.r 2) old.incoming.size,
   Staging.bytes w.mem (y.r 2) old.across.size⟩

-- Both components are read from the same final state.
def copiedPair (a b : Image) (x y : State) (v : View) (old : Publication.Pair) :=
  readBack x y old (output b y (output a x v))

theorem staged (a b : Image) (h : Ready x y v src old) : copiedPair a b x y v old = src.install old := by
  have first : Staging.bytes (output b y (output a x v)).mem (x.r 2) old.incoming.size =
      Staging.bytes (output a x v).mem (x.r 2) old.incoming.size := by
    unfold Staging.bytes
    congr 2
    funext i
    exact away b (after a h) h.retain i.isLt
  rw [copiedPair,readBack,first,copiedBytes a h.first,copiedBytes b (after a h)]
  rfl

structure Checked (a b : Staging.Image) (x y : State) (v : View)
    (src old : Publication.Pair) : Prop where
  first : Delivered a x v src.incoming.size old.incoming (output a x v)
    (install src.incoming old.incoming)
  second : Delivered b y (output a x v) src.across.size old.across (output b y (output a x v))
    (install src.across old.across)
  result : copiedPair a b x y v old = src.install old
  source : holds (output b y (output a x v)).mem (x.r 0) src.incoming ∧
    holds (output b y (output a x v)).mem (y.r 0) src.across

theorem checked (one : Laws a) (two : Laws b) (h : Ready x y v src old) :
    Checked a b x y v src old := by
  refine ⟨delivered one h.first,delivered two (after a h),staged a b h,?_,?_⟩
  · intro i hi
    rw [away b (after a h) h.protect hi,away a h.first ⟨h.first.split,h.first.keepSrc⟩ hi,
      h.first.source _ hi]
  intro i hi
  have g := after a h
  rw [away b g ⟨g.split,g.keepSrc⟩ hi,g.source _ hi]

end Twin
