-- @ref LLP 0049.019.005#endpoints-and-a-concrete-execution
import Path
namespace ArmBlock.Trace
open Laser.Portable

-- A reflected test for a concrete execution. All success facts must
-- go through sound below. In particular the checker has no oracle for
-- the contents of memory after a store.
abbrev Test := Env → Nat → State → Writes → Bool

def plain (e : Env) (pc : Nat) (s : State) (go : Test) (op : Op) : Bool :=
  match next e pc s op with
    | none => false
    | some (k,t) => go e k t []

def step (e : Env) (pc : Nat) (s : State) (go : Test) : Op → Bool
  | .pairStore d b a off =>
    let p := off.get s (s.r a)
    let w := Edit.pair p (s.v d) (s.v b)
    decide (s.result = none ∧ p%4 = 0 ∧ p+32 ≤ 18446744073709551616) &&
      go (Edit.replay e w) (pc+1) s w
  | .pairStoreW d b a off =>
    let p := off.get s (s.r a)
    let w := Edit.pairW p (s.r d) (s.r b)
    decide (s.result = none ∧ p%4 = 0 ∧ p+8 ≤ 18446744073709551616) &&
      go (Edit.replay e w) (pc+1) s w
  | .storePost d a off =>
    let w := [(s.r a,s.low d)]
    decide (s.result = none ∧ s.r a%4 = 0 ∧ s.r a+4 ≤ 18446744073709551616) &&
      go (Edit.replay e w) (pc+1) (s.set a (off.get s (s.r a))) w
  | op => plain e pc s go op

theorem implies {e pc s go op} (h : step e pc s go op = true) :
    Path.step e pc s (fun m k t w => go m k t w = true) op := by
  have other (o : Op) :
      plain e pc s go o = true →
        Path.ordinary e pc s (fun m k t w => go m k t w = true) o := by
    unfold Path.ordinary plain
    cases next e pc s o with
    | none => intro bad; contradiction
    | some st => cases st; exact id
  cases op with
  | pairStore | pairStoreW | storePost =>
    simp only [step,Bool.and_eq_true,decide_eq_true_eq] at h
    exact ⟨h.1.1,h.1.2.1,h.1.2.2,h.2⟩
  | _ => simp only [step,Path.step] at h ⊢; exact other _ h

def steps (ws : Words) (post : Test) : Nat → Test
  | 0, e, pc, s, acc => post e pc s acc
  | n+1, e, pc, s, acc =>
    match fetch ws pc with
    | none => false
    | some op => step e pc s (fun m k t w => steps ws post n m k t (acc++w)) op

theorem sound {ws post n e pc s acc}
    (h : steps ws post n e pc s acc = true) :
    ∃ k t w, Edit.Runs ws e pc s w k t ∧ post (Edit.replay e w) k t (acc++w) = true := by
  induction n generalizing e pc s acc with
  | zero => exact ⟨pc,s,[],.same,by rw [List.append_nil]; exact h⟩
  | succ n ih =>
    rw [steps] at h
    cases f : fetch ws pc with
    | none => rw [f] at h; contradiction
    | some a =>
      rw [f] at h
      dsimp only at h
      obtain ⟨k,t,v,r,go⟩ := Path.consume f (implies h)
      obtain ⟨j,u,w,q,done⟩ := ih go
      exact ⟨j,u,_,r.thenRun q,by rw [Edit.replay_append,← List.append_assoc]; exact done⟩

end ArmBlock.Trace
