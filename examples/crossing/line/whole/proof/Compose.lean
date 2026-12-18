-- @ref LLP 0049.019.004#carry-a-prefix-through-an-edit
import Advance
namespace Line.Edit
open Laser.Portable
open Search (Input Ready Args agreement)
variable {i : Input} (b : Batch i)

def Batch.init (m : Memory) (n : Nat) :=
  ∀ j, j < n → m (i.ptr j) = some (b.ends (j+1))

-- A stronger statement than comparing final bytes. Every address outside
-- the extension is absent even from the intermediate writes.
theorem Batch.frame (k n q : Nat)
    (free : ∀ j, i.n+k ≤ j → j < i.n+(k+n) → q ≠ i.ptr j) :
    (b.trace k n).avoids q := by
  induction n generalizing k with
  | zero => trivial
  | succ n ih =>
    rw [trace, Outcome.avoids]
    exact ⟨free _ (Nat.le_refl _) (by omega), ih (k+1) (fun j lo hi => free j (by omega) (by omega))⟩

theorem Batch.install (k n : Nat) (m) (valid : b.init m (i.n+k)) :
    b.init ((b.trace k n).replay m) (i.n+(k+n)) := by
  induction n generalizing k m with
  | zero => exact valid
  | succ n ih =>
    rw [trace,Outcome.replay,show k+(n+1) = k+1+n by omega]
    apply ih
    intro j hj
    by_cases last : j = i.n+k
    · subst j; rw [update,ite_eq_left rfl]; rfl
    · rw [update,ite_eq_right (show i.ptr j ≠ i.ptr (i.n+k) by unfold Input.ptr; omega)]
      exact valid j (by omega)

-- Decode the producer's ABI value. No independent index or array from
-- the caller can stand in for what the producer actually committed.
def Batch.after (out : Outcome) (result : Nat) : Input :=
  { i with env := {i.env with read := out.replay i.env.read}
           n := word (result / 4294967296)
           used32 := Nat.mod_lt _ (by decide)
           a := b.stream
           e := b.ends }

def call (j : Input) : ArmBlock.State where
  r := fun r => match r with
    | 0 => j.base | 1 => j.cap | 2 => j.n | 3 => j.x | 4 => j.env.output | _ => 0
  v := fun _ => ⟨0,0,0,0⟩
  f := ⟨false,false⟩
  result := none

theorem setup (j : Input) : Args j (call j) :=
  ⟨rfl,Nat.mod_eq_of_lt j.cap32,Nat.mod_eq_of_lt j.used32,Nat.mod_eq_of_lt j.pos32,rfl,rfl⟩

-- A logical rollback changes only the committed length. Keep the
-- actual post-memory and all those suffix words for future reuse.
def cut (j : Input) (n : Nat) (h : n ≤ j.n) : Input :=
  {j with n := n, used32 := Nat.lt_of_le_of_lt h j.used32}

theorem reuse {j : Input} (v : Ready j) (n) (h : n ≤ j.n) :
    Ready (cut j n h) :=
  ⟨⟨v.ok.1,Nat.le_trans h v.ok.2⟩,rollback v.sorted n h,
    Nat.lt_of_le_of_lt (ordered v.sorted h (Nat.le_refl _)) v.fits,
    fun k hk => v.init k (Nat.lt_of_lt_of_le hk h)⟩

structure Committed (out : Outcome) (result n : Nat) : Prop where
  best : Best b n
  writes : out = b.trace 0 n
  count : (b.after out result).n = i.n+n
  width : word result = b.width n
  success : result < 18446744073709551615
  fresh : Ready (b.after out result)
  frame : ∀ q, (∀ j, i.n ≤ j → j < i.n+n → q ≠ i.ptr j) →
    out.avoids q ∧ (b.after out result).env.read q = i.env.read q

theorem Committed.preservesCode {out result n} (c : Committed b out result n)
    (q : Nat) (lo : i.env.origin ≤ q) (hi : q < i.env.origin + imageBytes) :
    out.avoids q ∧ (b.after out result).env.read q = i.env.read q := by
  apply c.frame
  intro j _ bound
  have := b.codeLine
  have := c.best.space
  unfold Input.ptr
  omega

theorem commit (v : Ready i) {n} (best : Best b n) :
    Committed b (b.trace 0 n) (pack (i.n+n) (b.width n)) n := by
  have hi := Nat.le_trans best.space v.ok.1
  obtain ⟨hi32,lo32,valid⟩ := unpack hi best.narrow
  have count : (b.after (b.trace 0 n) (pack (i.n+n) (b.width n))).n = i.n+n := by
    simp only [Batch.after,hi32,word,Nat.mod_eq_of_lt (show i.n+n < 4294967296 by omega)]
  refine ⟨best,rfl,count,lo32,valid,?_,?_⟩
  · have init : b.init i.env.read i.n := by
      intro j hj
      rw [b.old v hj]
      exact v.init j hj
    have installed := b.install 0 n i.env.read init
    rw [Nat.zero_add] at installed
    refine ⟨⟨v.ok.1,by rw [count]; exact best.space⟩,fun _ _ => rfl,?_,?_⟩
    · rw [count]; exact best.narrow
    · intro j hj
      rw [count] at hj
      exact installed j hj
  · intro q free
    have h := b.frame 0 n q (by simpa using free)
    exact ⟨h,Outcome.frame _ _ h⟩

variable {b} {r : Nat → Nat}

-- The search result follows for any register state satisfying its ABI.
-- The explicit call below also witnesses that such a state exists.
theorem compose (args : Start b r) (pre : i.ok → Ready i ∧ b.loaded i.env.read)
    (extra : Nat) :
    let out := execute b r extra
    ∃ result, out.answer = some result ∧
      Returns i.env.read (initial r producer.params 0) producer.body result (out.replay i.env.read) ∧
      let j := b.after out result
      (if i.ok then ∃ n, Committed b out result n else
        out = .value 18446744073709551615 ∧ j.spec = 4294967295) ∧
      Agrees (restrict j) (call j) 96 Search.budget j.spec ∧
      ∀ s, Args j s → Agrees (restrict j) s 96 Search.budget j.spec := by
  let out := execute b r extra
  suffices h : ∃ result, out.answer = some result ∧
      (if i.ok then ∃ n, Committed b out result n else
        out = .value 18446744073709551615 ∧ (b.after out result).spec = 4294967295) ∧
      ((b.after out result).ok → Ready (b.after out result)) by
    obtain ⟨result,answer,post,ready⟩ := h
    exact ⟨result,answer,returns_of_run answer,post,agreement (setup _) ready,
      fun _ a => agreement a ready⟩
  by_cases ok : i.ok
  · obtain ⟨v,loaded⟩ := pre ok
    obtain ⟨n,best,e⟩ := fit args v loaded
    have c := commit b v best
    refine ⟨pack (i.n+n) (b.width n),?_⟩
    unfold out
    rw [e, b.result, Nat.zero_add, ite_eq_left ok]
    exact ⟨rfl,⟨n,c⟩,fun _ => c.fresh⟩
  · have e : out = .value 18446744073709551615 := by
      unfold out execute
      rw [show budget b.len+extra = stride*b.len+tailSteps+extra+entryBudget by unfold budget; omega]
      exact invalid args ok _ _
    refine ⟨18446744073709551615,?_⟩
    have bad : ¬ (b.after out 18446744073709551615).ok := by
      change ¬ (i.cap ≤ 1048576 ∧ 4294967295 ≤ i.cap)
      omega
    rw [ite_eq_right ok]
    exact ⟨by rw [e]; rfl,⟨e,by rw [Input.spec,ite_eq_right bad]⟩,fun p => False.elim (bad p)⟩

#print axioms compose
end Line.Edit
