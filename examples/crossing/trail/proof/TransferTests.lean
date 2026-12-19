-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import Transfer
namespace Trail.Feed.Tests
open ArmBlock Laser.Portable

def views : Views := ⟨4096,6,8192,3⟩

theorem withLoan : Loans views env := by
  constructor
  · exact ⟨by decide +kernel,by decide +kernel,by decide +kernel,by decide +kernel⟩
  · decide +kernel
  · decide +kernel
  · intro _
    unfold offCode
    decide +kernel

-- An alias is illegal even if the live cells happen to agree.
example : ¬ Loans { views with src := 8196 } env :=
  fun loan => (by decide +kernel : ¬ (6 = 0 ∨ 3 = 0 ∨ 8196+4*6 ≤ 8192 ∨ 8192+4*3 ≤ 8196)) loan.apart

example : ¬ Loans views {env with output := 8184+8} :=
  fun loan => (by decide +kernel : ¬ (8192+4*3 ≤ 8192 ∨ 8192+8 ≤ 8192)) (loan.data (by decide +kernel))

-- Here the first editable cell aliases only the high result word.
-- The output at 8192 is correctly aligned.
example : ¬ Loans {views with ptr := 8196} {env with output := 8192} :=
  fun loan => (by decide +kernel : ¬ (8196+4*3 ≤ 8192 ∨ 8192+8 ≤ 8196)) (loan.data (by decide +kernel))

-- The fourth input removes a freshly written 10. Shortening the
-- log leaves identical final storage but loses that required write.
def shortened : Writes := [(8192,8),(8196,9),(8200,7)]
theorem indistinguishable (m : Memory) : applyWrites m log = applyWrites m shortened := by
  funext p
  by_cases h : p = 8200 <;> simp [applyWrites,log,shortened,update,h]

example : Wide.checkWith (fun _ => true) writer.words answer shortened env 0 Trail.args [] = false :=
  by decide +kernel

example : Wide.checkWith (fun _ => true) writer.words answer
    [(8196,9),(8192,8),(8200,10),(8200,7)] env 0 Trail.args [] = false := by decide +kernel

-- At offset 19 the writer must jump back to the test, not to done.
def early : Words := writer.words.set 19 0x14000004
example : fetch early 19 = some (.jump 23) := by decide +kernel
example : Wide.checkWith (fun _ => true) early answer log env 0 Trail.args [] = false := by
  decide +kernel

-- A stale total reads the original third word 333 in place of 7.
example : fareEnv.read 8200 = some 7 ∧ env.read 8200 = some 333 := by decide +kernel
example : ¬ uses views fareEnv.read 12288 12304 (fareArgs.set 2 2) := by
  intro h
  exact (by decide +kernel : ¬ fareEnv.read 12288 = some (W ((fareArgs.set 2 2).r 2))) h.2.2.2.1

-- The actual writer needs to leave its test even on empty input.
-- Replace just the comparison at the header with a self jump.
open ArmBlock.Path
def stuckWriter := writer.words.set header 0x14000000

theorem noStutter : ¬ (process ⟨0,0,0,0⟩).Closed stuckWriter := by
  intro h
  let s : State := ⟨fun j => if j = 5 then env.output else 0,fun _ => ⟨0,0,0,0⟩,
    ⟨false,false⟩,none⟩
  let a : Views := ⟨0,0,0,0⟩
  obtain ⟨u,_,ready⟩ := enter (a:=a) (n:=0) (m:=env.read) s.r rfl rfl rfl rfl rfl
    (by decide) (by decide)
  have live : (process a).live ⟨0,0,u⟩ env s :=
    ⟨by simp [regs,args,s,a,W,X],Nat.zero_le _,
     by simp [accessible,Ready,a],ready⟩
  obtain ⟨_,post,⟨fuel,path⟩,next⟩ := h _ _ _ live
  have fetched : fetch stuckWriter header = some (.jump header) := by decide +kernel
  have taken : post (.cut header) s [] := by
    change wp (decodeAll stuckWriter) [header,publishPC] post (fuel+1) false env header s [] at path
    cases fuel <;> simp [wp,lookup,fetched,step,change,ordinary,ArmBlock.next] at path
    exact path
  have jumped : Edit.Runs stuckWriter env header s [] header s :=
    .plain fetched rfl .same
  have := next _ _ _ taken jumped
  simp [Loop.nextGoal,process] at this

#print axioms noStutter
#print axioms indistinguishable
end Trail.Feed.Tests
