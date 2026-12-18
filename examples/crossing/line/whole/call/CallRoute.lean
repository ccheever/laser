-- @ref LLP 0049.017.010.004#one-occurrence
import Actions
namespace ArmBlock.Link
open Laser.Portable

-- Select a direct occurrence. This uses the checked list, excluding
-- the tail. Both occurrences can name the same target.
def atCall : Nat → List CallOp → List CallOp
  | 0,xs => xs
  | i+1,xs => atCall i (after xs)

def requested (i : Nat) (a : LinkedEntry) (setup : List CallOp) :=
  let rest := atCall i caller.ops
  caller.checked linkedEntries && decide (lead rest = setup) &&
    decide (rest = setup ++ .branch true a.symbol :: after rest)

def first := requested 0 mainEntry [.push 16,.frame]
def directTo (worker : LinkedEntry) := requested 1 worker [.load 0 2 0,.move 1 3,.offset 2 2 4]
def viaTo (worker : LinkedEntry) := requested 1 worker [.load 0 2 0,.move 9 3,.move 1 9,.offset 2 2 4]

def direct := directTo mainEntry
def via := viaTo mainEntry

-- Deliberately separate an exact argument setup from what happens
-- to the result. Test the real continuation with the memory channel
-- varied independently of all registers.
def usesSecond :=
  ∀ (s : Cpu) (f : Saved), s.regs.r 2 = 512 → s.saved = some f → f.size = 16 →
    ∀ x, ∃ t, segment 2032 {s with mem:=update s.mem 512 x} (lead (atCall 2 caller.ops)) = some t ∧
      W (t.regs.r 0) = W x

-- A concrete witness must be able to restore the saved frame and
-- reach the tail. A rejected plan need never be run natively.
def sample : Cpu :=
  let r : State := ⟨fun i => if i=2 then 512 else if i=3 then 6 else 0,
    fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩
  ⟨r,fun _ => none,2032,some ⟨16,0,0,fun _ => none⟩⟩

def probe (x : Nat) :=
  (segment 2032 {sample with mem:=update sample.mem 512 x} (lead (atCall 2 caller.ops))).map
    (fun t => W (t.regs.r 0))

theorem misses (h : probe 5 = some 6) : ¬ usesSecond := by
  intro ok
  obtain ⟨t,step,out⟩ := Option.map_eq_some_iff.mp h
  obtain ⟨u,path,val⟩ := ok sample ⟨16,0,0,fun _ => none⟩ rfl rfl rfl 5
  rw [step] at path
  cases path
  exact (by decide : 6 ≠ W 5) (out.symm.trans val)

#print axioms misses
end ArmBlock.Link
