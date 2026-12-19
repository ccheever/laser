-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import Rank
import FareSource
namespace Trail.Fare
open ArmBlock ArmBlock.Path Laser.Portable
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

def header := (reader.location? "test").get (by decide +kernel)
section Contract
def clean (e : Env) (s : State) :=
  s.result = none ∧ s.r 3 = e.output ∧ e.output + 4 ≤ 18446744073709551616

end Contract

def live (p n : Nat) (xs : Nat → Nat) (i : Nat) (e : Env) (s : State) :=
  clean e s ∧ s.r 0 = p ∧ W (s.r 2) = n ∧ s.r 4 = i ∧ s.r 5 = total xs i ∧
  i ≤ n ∧ n ≤ 1048576 ∧ (0 < n → p%4 = 0 ∧ p + 4*n ≤ 18446744073709551616) ∧ prefixAt e.read p n xs

def result (x : Nat) : Post
  | .ret _, t, w => w = [] ∧ t.r 0 = 0 ∧ t.result = some x
  | .cut _, _, _ => False

def count (p n : Nat) (xs : Nat → Nat) : Loop Nat :=
  ⟨[header],[],fun _ => header,fun i => n-i,live p n xs,fun _ _ => result (total xs n)⟩

variable {e : Env} {s : State} {i p n : Nat} {xs : Nat → Nat}

def visit (p n : Nat) (xs : Nat → Nat) (i : Nat) (e : Env) : Post
  | .cut k, t, w => k = header ∧ i < n ∧ w = [] ∧ live p n xs (i+1) e t
  | .ret _, t, w => w = [] ∧ t.r 0 = 0 ∧ t.result = some (total xs n)

theorem iteration (ok : live p n xs i e s) :
    Loop.Segment reader.words [header] e header s (visit p n xs i e) := by
  obtain ⟨⟨empty,out,room⟩,base,len,index,sum,le,small,area,readable⟩ := ok
  have cnt : W n = n := Nat.mod_eq_of_lt (by omega)
  have pos : W i = i := Nat.mod_eq_of_lt (by omega)
  have enough := bounded xs i
  have fit : W (total xs i) = total xs i := Nat.mod_eq_of_lt (by omega)
  have slot : X e.output = e.output := Nat.mod_eq_of_lt (by omega)
  have hs (x y) : (compare32 x y).test .hs = decide (x ≥ y) := rfl
  refine ⟨10,?_⟩
  conv in decodeAll _ => cbv
  conv in (occs := *) header => cbv
  by_cases more : i < n
  · have lt : ¬i ≥ n := by omega
    obtain ⟨align,extent⟩ := area (by omega)
    have a : X (p+i*4) = p+4*i := by
      rw [Nat.mul_comm i]; exact Nat.mod_eq_of_lt (by omega)
    have aligned : (p+4*i)%4=0 := by omega
    have within : p+4*i<18446744073709551616 := by omega
    have cell := readable i more
    have inc : W (i+1) = i+1 := Nat.mod_eq_of_lt (by omega)
    have lo : W (total xs i + word (xs i)%256) = total xs i + word (xs i)%256 :=
      Nat.mod_eq_of_lt (by omega)
    have hi : W (total xs i + word (xs i)%256 + 1) = total xs i + word (xs i)%256 + 1 :=
      Nat.mod_eq_of_lt (by omega)
    have byte : W (word (xs i)) &&& 255 = word (xs i)%256 := by
      rw [lowByte]; exact Nat.mod_mod_of_dvd _ (by decide : 256 ∣ 4294967296)
    have byte' : W (xs i) &&& 255 = word (xs i)%256 := lowByte _
    have val : total xs (i+1) = total xs i + word (xs i)%256 + 1 := by rw [total]; omega
    simp (config := { maxSteps := 150000 }) [wp,step,change,ordinary,ArmBlock.next,exec,Operand.get,
      State.low,State.set,State.flags,clip,Option.join,guard,Addr.get,Env.load,visit,live,clean, *]
    -- @ref LLP 0049.017.011#replacing-the-reader
    -- The fetched back edge must target this image's tail label.
    exact ⟨by decide +kernel,by omega⟩
  · have ge : i ≥ n := by omega
    run_path
    simp [visit,show i=n by omega]

theorem closed (p n : Nat) (xs : Nat → Nat) : (count p n xs).Closed reader.words := by
  intro i e s ok
  refine ⟨by simp [count],_,iteration ok,?_⟩
  intro exit t w h _
  cases exit with
  | ret => exact h
  | cut k =>
    obtain ⟨rfl,lt,rfl,state⟩ := h
    simp only [Loop.nextGoal,count,List.mem_singleton,ite_true]
    exact ⟨i+1,trivial,by omega,state,fun _ _ _ tail => tail⟩

section ScalarEntry
def entry (p c n : Nat) (e : Env) (xs : Nat → Nat) : Post
  | .cut k, t, w => k = header ∧ w = [] ∧ c ≤ 1048576 ∧ n ≤ c ∧ live p n xs 0 e t
  | .ret _, t, w => w = [] ∧ t.r 0 = 0 ∧ t.result = some (answer xs c n)

section Contract
def storage (e : Env) (p c n : Nat) (xs : Nat → Nat) :=
  c ≤ 1048576 → n ≤ c → (0 < n → p%4 = 0 ∧ p+4*n ≤ 18446744073709551616) ∧
    prefixAt e.read p n xs

end Contract

theorem enter {c} (ready : clean e s) (src : s.r 0 = p)
    (len : W (s.r 1) = c) (used : W (s.r 2) = n) (free : storage e p c n xs) :
    Reaches reader.words [header] e 0 s (entry p c n e xs) := by
  obtain ⟨empty,out,room⟩ := ready
  have slot : X e.output = e.output := Nat.mod_eq_of_lt (by omega)
  have cap : W c = c := by rw [← len,word32]
  have cnt : W n = n := by rw [← used,word32]
  linked_path
  conv in header => cbv
  by_cases big : c > 1048576
  · run_path
    simp [entry,answer,big]
  by_cases bad : n > c
  · run_path
    simp [entry,answer,bad]
  have small : c ≤ 1048576 := by omega
  have valid : n ≤ c := by omega
  obtain ⟨area,reads⟩ := free small valid
  run_path
  simp [entry,small,valid,live,clean,src,out,room,cnt,total,
    reads,show n ≤ 1048576 by omega]
  exact ⟨by decide +kernel,area⟩

theorem machine {c} (ready : clean e s) (src : s.r 0 = p)
    (len : W (s.r 1) = c) (used : W (s.r 2) = n) (free : storage e p c n xs) :
    ∃ k t, Edit.Runs reader.words e 0 s [] k t ∧ fetch reader.words k = some .ret ∧
      t.r 0 = 0 ∧ t.result = some (answer xs c n) ∧ reader.frame.kept s t := by
  obtain ⟨exit,t,w,f,r,h⟩ := enter ready src len used free
  cases exit with
  | ret k =>
    obtain ⟨rfl,a,b⟩ := h
    exact ⟨k,t,r,f,a,b,Edit.preserved roles.2.2.2.2 r⟩
  | cut k =>
    obtain ⟨rfl,rfl,small,valid,state⟩ := h
    obtain ⟨last,u,v,ret,rest,post⟩ :=
      (count p n xs).run (closed p n xs) (x:=0) (e:=e) (s:=t) state
    cases last with
    | cut => contradiction
    | ret j =>
      obtain ⟨rfl,a,b⟩ := post
      have joined := r.thenRun rest
      have good : answer xs c n = total xs n := by unfold answer; split <;> first | rfl | omega
      exact ⟨j,u,joined,ret,a,good.symm ▸ b,Edit.preserved roles.2.2.2.2 joined⟩

end ScalarEntry

-- This theorem compares the two actual definitions in the linked
-- image. It does not determine who grants the storage loan.
theorem agrees {c} (ready : clean e s) (atImage : e.origin = reader.origin)
    (slot : Edit.Slot e []) (src : s.r 0 = p)
    (len : W (s.r 1) = c) (used : W (s.r 2) = n) (free : storage e p c n xs) :
    e.origin = reader.origin ∧ Edit.Slot e [] ∧
    run e.read (3*n+5) (initial s.r reader.source.params 0) reader.source.body =
        .value (answer xs c n) ∧
    ∃ k t, Edit.Runs reader.words e 0 s [] k t ∧ fetch reader.words k = some .ret ∧
      t.r 0 = 0 ∧ t.result = some (answer xs c n) ∧ reader.frame.kept s t := by
  subst p
  exact ⟨atImage,slot,portable s.r (fun small valid => (free small valid).2) len used,
    machine ready rfl len used free⟩

#print axioms agrees
end Trail.Fare
