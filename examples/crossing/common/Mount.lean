-- @ref LLP 0049.017.014#executing-the-provider
import RunScan
import ReplayLeaf
import VMStamp
namespace Mount
open Route ByteLeaf Journal VMStamp ScanLaw RunScan

def invoke (p : Text) (budget : Nat → Nat) : Call := fun dest s m => do
  guard (dest == (p.pc : Int))
  let y ← p.run m 0 (budget (low (s.r 1)).toNat) s []
  guard (y.link == s.r 30)
  return ({r := y.r},edits y.log)

theorem ignoreReads (xs : List UInt8) (a : Word) (l : Log) :
    edits (visits a xs l) = edits l := by
  induction xs generalizing a l with
  | nil => rfl
  | cons b bs ih => rw [visits,ih]; rfl

theorem convention {t s : Regs} (h : Saved s t) (status : t 0 = 0) :
    ({r := t} : State) = back {r := s} t 0 := by
  unfold back
  congr 1
  funext i
  simp only [beq_iff_eq,Bool.or_eq_true,Bool.and_eq_true,decide_eq_true_eq]
  split
  · subst i; exact status
  split
  · exact h i (by omega)
  · rfl

-- The public caller must grant an actual byte view away from the
-- output and status cells. The output grant is derived at the call.
def input (i : Site) (r : Regs) (m : Memory) := replay m (initialized i r)

structure Loan (i : Site) (r : Regs) (m : Memory) (xs : List UInt8) : Prop where
  frame : Frame r
  slice : Slice i r
  nonnull : r 26 ≠ 0
  view : View (ByteView.read m) (r 26 + r i.cursor) xs
  length : xs.length = (r 20).toNat - (r i.cursor).toNat
  away : ByteView.Apart (r 26) (r 20).toNat (slot i r) ∧
    ByteView.Apart (r 26) (r 20).toNat (saved i r)

theorem Loan.preserve {i r m xs} (h : Loan i r m xs) {post : Memory}
    (outside : ∀ a, a ≠ slot i r → a ≠ saved i r → post a = m a) :
    ByteView.Same m post (r 26) (r 20).toNat := by
  apply ByteView.frame (cells := fun a => a = slot i r ∨ a = saved i r)
  · intro a miss
    exact outside a (fun hit => miss (.inl hit)) (fun hit => miss (.inr hit))
  intro a hit
  rcases hit with rfl|rfl
  · exact h.away.1
  · exact h.away.2

theorem Loan.viewAfter {i r m xs} (h : Loan i r m xs) {post : Memory}
    (same : ByteView.Same m post (r 26) (r 20).toNat) :
    View (ByteView.read post) (r 26 + r i.cursor) xs := by
  have len := h.length
  obtain ⟨valid,range,_⟩ := h.slice
  have n : (r 26 + r i.cursor).toNat = (r 26).toNat + (r i.cursor).toNat := by
    rw [BitVec.toNat_add,Nat.mod_eq_of_lt (by omega)]
  exact same.view range (by omega) (by omega) h.view

theorem Loan.before {i r m xs} (h : Loan i r m xs) :
    View (ByteView.read (input i r m)) (r 26 + r i.cursor) xs := by
  apply h.viewAfter
  apply h.preserve
  intro a miss _
  apply Journal.frame
  simp [initialized,Event.cells,Write.cells,offset,miss]

theorem Loan.grant {i r m xs} (h : Loan i r m xs) :
    Grant (entry i r).r (ByteView.read (input i r m)) xs := by
  obtain ⟨valid,extent,limit⟩ := h.slice
  obtain ⟨_,room,aligned⟩ := h.frame
  have p : (r 26 + r i.cursor).toNat = (r 26).toNat + (r i.cursor).toNat := by
    rw [BitVec.toNat_add,Nat.mod_eq_of_lt (by omega)]
  have n : (r 20 - r i.cursor).toNat = xs.length := by
    rw [BitVec.toNat_sub_of_le (by rw [BitVec.le_def];exact valid),h.length]
  have s := (places h.frame i).1
  have off : 636 ≤ resultOffset i ∧ resultOffset i ≤ 640 ∧ resultOffset i % 4 = 0 := by
    cases i <;> decide
  have len := h.length
  have sep := h.away.1
  unfold ByteView.Apart at sep
  refine ⟨h.before,?_,by omega,?_,?_,?_,?_,?_⟩
  · change (low (r 20 - r i.cursor)).toNat = _
    rw [lowEq (by omega),n]
  · change (r 26 + r i.cursor).toNat + xs.length < _
    omega
  · change (slot i r).toNat % 4 = 0
    omega
  · change (slot i r).toNat + 4 ≤ _
    omega
  · have nn : (r 26).toNat ≠ 0 := fun bad => h.nonnull (BitVec.eq_of_toNat_eq bad)
    change r 26 + r i.cursor ≠ 0 ∧ slot i r ≠ 0
    constructor <;> intro bad <;> have zero := congrArg BitVec.toNat bad <;>
      rw [show (0 : Word).toNat = 0 by rfl] at zero <;> omega
  · change xs.length = 0 ∨ (r 26 + r i.cursor).toNat + xs.length ≤ (slot i r).toNat ∨
      (slot i r).toNat + 4 ≤ (r 26 + r i.cursor).toNat
    omega

def Body (p : Text) (budget : Nat → Nat) (m : Memory) (s : State)
    (xs : List UInt8) (y : ReturnState) :=
  p.run m 0 (budget xs.length) s [] = some y ∧
  execute p.code terminal (budget xs.length) p.pc s ([],m) = some (y,applyEdits m y.log) ∧
    y.link = s.r 30 ∧ Saved s.r y.r ∧ y.r 0 = 0 ∧
    y.log = .write (s.r 2) (packed (Prefix.scan xs)) ::
      visits (s.r 0) (inspected xs) []

theorem provide {p budget i r m xs} (worker : Verified p budget)
    (h : Loan i r m xs) :
    ∃ y, Body p budget (input i r m) (entry i r) xs y ∧
      Reply i p.pc r y.r m 0 (packed (Prefix.scan xs)) (invoke p budget) := by
  obtain ⟨y,run,link,save,status,log⟩ := worker (input i r m) _ xs h.grant
  refine ⟨y,⟨run,returned run,link,save,status,log⟩,?_⟩
  change p.run (replay m (initialized i r)) 0 (budget xs.length) (entry i r) [] = some y at run
  unfold Reply invoke
  rw [h.grant.len,run]
  simp only [link,beq_self_eq_true,guard,ite_true,bind,Option.bind,pure,log,edits,ignoreReads]
  rw [convention save status]
  rfl

def Observed (i : Site) (code : Code) (c : Call) (r other : Regs)
    (m : Memory) (a : Prefix.Answer) :=
  ∃ y, run (job i code) c {r := r} m = some y ∧
    match i with
    | .first =>
      (y.state.r 24).toNat = (r 23).toNat + a.count ∧ (y.state.r 24).toNat ≤ (r 20).toNat ∧
      y.stop = .exit (if (y.state.r 24).toNat < (r 20).toNat then i.taken else i.pass)
    | .second =>
      (y.stop,y.state.r 2) = if a.ascii then (.exit i.pass,idx a.count)
        else (.exit i.taken,other 2)

theorem interpret {i pc code r other m c xs} (h : Loan i r m xs)
    (sent : Delivered i pc code r other m 0 (packed (Prefix.scan xs)) c) :
    Observed i code c r other m (Prefix.scan xs) := by
  have inside := Prefix.size xs
  have size := h.grant.size
  have fit : (Prefix.scan xs).count < 2^31 := by omega
  have word : low (packed (Prefix.scan xs)) = packed (Prefix.scan xs) := packedLow fit _
  have fields : count (low (packed (Prefix.scan xs))) = idx (Prefix.scan xs).count := by
    rw [word];exact unmask fit _
  have number : (count (low (packed (Prefix.scan xs)))).toNat = (Prefix.scan xs).count := by
    rw [fields,small (by omega)]
  have high : (low (packed (Prefix.scan xs))).toNat.testBit 31 = (Prefix.scan xs).ascii := by
    rw [word];exact ScanLaw.flag fit _
  cases i
  · have ok : FitsCount .first r (packed (Prefix.scan xs)) := by
      unfold FitsCount
      rw [number,←h.length]
      exact inside
    have seen := sent.advance h.slice rfl ok
    rw [number] at seen
    exact seen
  · have seen := sent.flag rfl
    rw [high,fields] at seen
    exact seen

def Preserved (i : Site) (pc : Nat) (code : Code) (c : Call)
    (r other : Regs) (m : Memory) (xs : List UInt8) :=
  let v := packed (Prefix.scan xs)
  let y := response i pc r other 0 v (low v)
  let post := replay m (pending i pc r 0 v)
  run (job i code) c {r := r} m = some ⟨y.state,y.stop,post⟩ ∧
  ByteView.Same m post (r 26) (r 20).toNat ∧
  View (ByteView.read post) (r 26 + r i.cursor) xs ∧
  ∀ j, j < 4 → ByteView.read post (slot i r + idx j) = ByteView.lane v j

theorem preserve {i pc code r other m c xs} (h : Loan i r m xs)
    (sent : Delivered i pc code r other m 0 (packed (Prefix.scan xs)) c) :
    Preserved i pc code c r other m xs := by
  let v := packed (Prefix.scan xs)
  let post := replay m (pending i pc r 0 v)
  obtain ⟨_,_,_,exec,_,_,_,_,_,_,word,_,outside⟩ := sent
  have small : low v = v := packedLow (by
    have := Prefix.size xs
    have := h.grant.size
    omega) _
  have same := h.preserve outside
  refine ⟨exec,same,h.viewAfter same,?_⟩
  intro j lt
  have align : (slot i r).toNat % 4 = 0 := h.grant.align
  change ByteView.read post (slot i r + BitVec.ofNat 64 j) = _
  have w : post (slot i r) = v := word.trans small
  rw [ByteView.bytesAt align lt,w]

def Through (p : Text) (budget : Nat → Nat) (i : Site) (code : Code) :=
  ∀ r m xs, Loan i r m xs →
    ∃ y, Body p budget (input i r m) (entry i r) xs y ∧
      Delivered i p.pc code r y.r m 0 (packed (Prefix.scan xs)) (invoke p budget) ∧
      Preserved i p.pc code (invoke p budget) r y.r m xs ∧
      Observed i code (invoke p budget) r y.r m (Prefix.scan xs)

-- The implementation chosen at the BL address also supplies the
-- registers, footprint, output, and continuation of the invocation.
theorem install {p budget i code} (worker : Verified p budget) (caller : Checked i p.pc code) :
    Through p budget i code := by
  intro r m xs h
  obtain ⟨y,body,reply⟩ := provide worker h
  have sent := delivery caller r y.r m 0 _ h.frame _ reply
  exact ⟨y,body,sent,preserve h sent,interpret h sent⟩

end Mount
