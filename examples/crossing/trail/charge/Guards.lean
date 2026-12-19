-- @ref LLP 0049.017.011#the-experiment-i-stand-behind
import Refusal
import NoExit
namespace Trail.Feed.Charge
open ArmBlock ArmBlock.Link ArmBlock.Path Laser.Portable
set_option maxHeartbeats 3000000
set_option maxRecDepth 8192

-- A guard is modeled here, never inserted into a linked caller.
-- Every completion of the evidence must satisfy the taken edge.
def permits (evidence guard : Nat → Nat → Prop) :=
  ∀ cell reg, evidence cell reg → guard cell reg → W reg = cell

def arms (reject : Nat → Prop) (cell reg : Nat) :=
  (cell ≤ 1048576 ∧ W reg = cell) ∨ (cell = 4294967295 ∧ reject reg)

def cleared := arms (· = 0)
def unknown := arms (fun _ => True)

-- Check both linked epilogues for every symbolic entry. The
-- writer proof supplies the success bound or the rejection sentinel
-- before the store. No branch in a caller is assumed or proved.
theorem exitEvidence {e : Env} {s : State} {pc x : Nat}
    (fits : e.output+8 ≤ 18446744073709551616)
    (clear : s.result = none) (slot : s.r 5 = e.output)
    (value : s.r 6 = x) (size : x < 18446744073709551616)
    (arm : (pc = publishPC ∧ W x ≤ 1048576) ∨ (pc = badPC ∧ W x = 4294967295)) :
    Wide.End writer.words e pc s x (fun u => cleared (W x) (u.r 6)) := by
  let test := fun u : State => decide ((W x ≤ 1048576 ∧ W (u.r 6) = W x) ∨
    (W x = 4294967295 ∧ u.r 6 = 0))
  suffices h : Wide.finishWith test writer.words x [] e pc s [] = true by
    obtain ⟨a,d,b,off,k,t,f,p,q,v,r,o,y,last⟩ := (Wide.endOfWith h).2
    simp only [test,decide_eq_true_eq] at last
    exact ⟨a,d,b,off,k,t,f,p,q,v,r,o,y,last⟩
  have base : X e.output = e.output := Nat.mod_eq_of_lt (by omega)
  have good : X x = x := Nat.mod_eq_of_lt size
  have f : fetch writer.words pc = some (.output64 6 5 (.plus 0)) := by
    rcases arm with ⟨rfl,_⟩|⟨rfl,_⟩ <;> decide +kernel
  simp [Wide.finishWith,f,clear,above,slot,base,value,good]
  rcases arm with ⟨rfl,bound⟩|⟨rfl,bad⟩
  all_goals
    conv in writer.words.length => cbv
    repeat
      rw [Trace.seek]
      conv in fetch _ _ => cbv
      simp [Wide.exit]
      try
        rw [Trace.step_iff]
        simp [Path.step,Path.change,Path.ordinary,ArmBlock.next,exec]
    simp [Wide.returned,State.set,test, *] <;> decide +kernel

#print axioms exitEvidence

theorem guardEdges :
    ¬ permits cleared (fun _ r => W r ≠ 4294967295) ∧
    ¬ permits unknown (fun _ r => r ≠ 0) ∧
    ¬ permits (arms (fun r => W r = 0)) (fun _ r => r ≠ 0) ∧
    permits cleared (fun _ r => r ≠ 0) ∧
    ¬ (∀ c, cleared c 0 → c = 4294967295) ∧
    permits unknown (fun c _ => c ≠ 4294967295) := by
  refine ⟨fun h => ?_,fun h => ?_,fun h => ?_,?_,fun h => ?_,?_⟩
  · exact (by decide : 0 ≠ 4294967295) (h _ 0 (.inr ⟨rfl,rfl⟩) (by decide))
  · exact (by decide : 1 ≠ 4294967295) (h _ 1 (.inr ⟨rfl,trivial⟩) (by decide))
  · exact (by decide : W 4294967296 ≠ 4294967295)
      (h _ 4294967296 (.inr ⟨rfl,rfl⟩) (by decide))
  · rintro c r (⟨_,ok⟩|⟨_,bad⟩) g
    · exact ok
    · exact False.elim (g bad)
  · exact (by decide : 0 ≠ 4294967295) (h 0 (.inl ⟨by decide,rfl⟩))
  · rintro c r (⟨_,ok⟩|⟨bad,_⟩) g
    · exact ok
    · exact False.elim (g bad)

-- Success can have a nonzero x6 and a zero live length. Two
-- identical inputs append one ID, then remove it.
theorem consumedEmpty :
    (let s := (invalidArgs.set 0 4096 |>.set 1 2 |>.set 4 0)
     let e := {env with read := update env.read 4100 8}
     run e.read 128 (initial s.r writer.source.params 0) writer.source.body =
       prependWrites [(8192,8)] (.value (pack 2 0)) ∧
     Wide.checkWith (fun u => u.r 6 == 8589934592 && W (u.r 6) == 0) writer.words
       (pack 2 0) [(8192,8)] e 0 s [] = true) := by decide +kernel

-- The same linked writer and register caller yield zero for both
-- an empty success and rejection. Only the former has price zero.
theorem zeroIsAmbiguous :
    Refusal.leaves 0 = true ∧
    Wide.checkWith (fun u => W (u.r 6) == 3) writer.words answer log env 0 Trail.args [] = true ∧
    (let s := invalidArgs.set 4 0
     run invalidEnv.read 32 (initial s.r writer.source.params 0) writer.source.body = .value 0 ∧
     Wide.checkWith (fun u => W (u.r 6) == 0) writer.words 0 [] invalidEnv 0 s []) ∧
    Trace.seek reader.words Wide.exit (Wide.returned reader.words 0)
      128 true ⟨reader.origin,invalidEnv.read,12296⟩ 0 (fareArgs.set 2 0 |>.set 3 12296) [] = true := by
  decide +kernel

#print axioms consumedEmpty
#print axioms guardEdges
#print axioms zeroIsAmbiguous
end Trail.Feed.Charge
