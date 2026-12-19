-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import FeedSource
import Rank
namespace Trail.Feed
open ArmBlock ArmBlock.Path Laser.Portable
set_option maxHeartbeats 4000000
set_option maxRecDepth 8192

-- @ref LLP 0049.017.011#replacing-the-writer
section Positions
def firstPC := (writer.location? "test").get (by decide +kernel)
def header := (writer.location? "scalar").getD firstPC
def publishPC := (writer.location? "done").get (by decide +kernel) + 1
end Positions

section Contract
def args (a : Views) (e : Env) (s : State) :=
  s.result = none ∧ s.r 5 = e.output ∧ s.r 0 = a.src ∧ W (s.r 1) = a.len ∧
  s.r 2 = a.ptr ∧ W (s.r 3) = a.cap

structure Areas (a : Views) : Prop where
  len : a.len ≤ 1048576
  src : 0 < a.len → a.src%4 = 0 ∧ a.src+4*a.len ≤ 18446744073709551616
  buf : 0 < a.cap → a.ptr%4 = 0 ∧ a.ptr+4*a.cap ≤ 18446744073709551616
  apart : a.len = 0 ∨ a.cap = 0 ∨ a.src+4*a.len ≤ a.ptr ∨ a.ptr+4*a.cap ≤ a.src

def accessible (a : Views) (m : Memory) (n : Nat) :=
  Ready a.len a.len m a.src ∧ Ready a.cap n m a.ptr

end Contract

def regs (a : Views) (e : Env) (s : State) (i n : Nat) :=
  args a e s ∧ s.r 6 = i ∧ s.r 4 = n ∧ s.r 9 = X (a.ptr+4*n)

-- @ref LLP 0049.017.011#reusing-a-loop-before-linking
section AtEntry
def badPC := (writer.location? "invalid").get (by decide +kernel) + 1

def initialPost (a : Views) (e : Env) (n : Nat) : Post
  | .ret _, _, _ => False
  | .cut k, t, w => w = [] ∧
    if a.cap > 1048576 ∨ n > a.cap then
      k = badPC ∧ t.result = none ∧ t.r 5 = e.output ∧ t.r 6 = 18446744073709551615
    else k = firstPC ∧ regs a e t 0 n

variable {a : Views} {e : Env} {s : State} {i n : Nat} {u : Locals}

theorem start (ok : args a e s) (used : W (s.r 4) = n) :
    Reaches writer.words [firstPC,badPC] e 0 s (initialPost a e n) := by
  obtain ⟨empty,out,src,len,ptr,cap⟩ := ok
  have width : W a.cap = a.cap := by rw [← cap,word32]
  have cnt : W n = n := by rw [← used,word32]
  have h := Eq.refl firstPC
  conv at h => rhs; cbv
  linked_path
  conv in firstPC => cbv
  conv in badPC => cbv
  by_cases big : a.cap > 1048576
  · run_path
    simp [initialPost,big,out] <;> decide +kernel
  by_cases bad : n > a.cap
  · run_path
    simp [initialPost,bad,out] <;> decide +kernel
  run_path
  simp [initialPost,big,bad,h,regs,args,out,src,len,ptr,cap,Nat.mul_comm n]

end AtEntry

def after (n : Nat) (w : Writes) := if w = [] then n-1 else n+1

def visit (a : Views) (e : Env) (u : Locals) (i n : Nat) : Post
  | .ret _, _, _ => False
  | .cut k, t, w =>
    if k = header then
      i < a.len ∧ proceeds a e.read u w (i+1) (after n w) ∧
        regs a (Edit.replay e w) t (i+1) (after n w) ∧
        (w = [] ∨ (n < a.cap ∧ ∃ x, w = [(a.ptr+4*n,x)]))
    else k = publishPC ∧ w = [] ∧ t.result = none ∧ t.r 5 = e.output ∧
      t.r 6 = pack i n ∧ stops e.read u i n

end Trail.Feed
