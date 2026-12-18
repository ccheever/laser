-- @ref LLP 0049.019.004#carry-a-prefix-through-an-edit
import Compose
namespace Line.Edit.Trials
open Laser.Portable

-- One committed end at five. A tie and a two-unit advance fit,
-- the third does not. No initialization of the spare suffix.
def memory : Memory
  | 4096 => some 5
  | 8192 => some 0
  | 8196 => some 2
  | 8200 => some 1
  | _ => none

def input (used) (h : used < 4294967296) : Search.Input where
  env := ⟨0,memory,1024⟩
  base := 4096
  cap := 4
  n := used
  x := 5
  a := fun _ => 5
  e := total (fun _ => 5)
  cap32 := by decide
  used32 := h
  pos32 := by decide
  origin := by decide
  aligned := by decide
  extent := by decide
  slot := by decide
  apart := by decide

def batch {n h} (limit : Nat) (l : limit < 4294967296) : Batch (input n h) where
  src := 8192
  len := 3
  adv := fun j => match j with | 0 => 0 | 1 => 2 | _ => 1
  limit := limit
  len32 := by decide
  limit32 := l
  align := by decide
  extent := by decide
  codeLine := by right; rw [Line.Edit.size]; exact (by decide : 0+540 ≤ 4096)
  codeInput := by right; rw [Line.Edit.size]; exact (by decide : 0+540 ≤ 8192)
  codeSlot := by right; rw [Line.Edit.size]; exact (by decide : 0+540 ≤ 1024)
  slot := by right; exact (by decide : 1024+4 ≤ 8192)
  separate := by right; exact (by decide : 4096+4*4 ≤ 8192)

def regs (used limit : Nat) : Nat → Nat
  | 0 => 8192 | 1 => 4294967299 | 2 => 4096 | 3 => 4294967300
  | 4 => used | 5 => limit | _ => 0

def grow := batch (n:=1) (h:=by decide) 7 (by decide)
def reject := batch (n:=5) (h:=by decide) 7 (by decide)
def smaller := batch (n:=1) (h:=by decide) 4 (by decide)

theorem growing : Agrees (restrict (grow.after (execute grow (regs 1 7)) (pack 3 7)))
    (call (grow.after (execute grow (regs 1 7)) (pack 3 7))) 96 Search.budget 2 := by
  have a : Start grow (regs 1 7) := ⟨rfl,rfl,rfl,rfl,rfl,rfl⟩
  have v : Search.Ready (input 1 (by decide)) := by
    refine ⟨by decide,fun _ _ => rfl,by decide,?_⟩
    intro j hj
    change j < 1 at hj
    obtain rfl : j = 0 := by omega
    rfl
  have h : grow.loaded memory := by
    intro j hj
    change j < 3 at hj
    have : j = 0 ∨ j = 1 ∨ j = 2 := by omega
    rcases this with rfl|rfl|rfl <;> exact ⟨rfl,by decide⟩
  obtain ⟨result,answer,_,_,search,_⟩ := compose a (fun _ => ⟨v,h⟩) 0
  have out : execute grow (regs 1 7) 0 = .wrote 4100 5 (.wrote 4104 7 (.value (pack 3 7))) := by
    decide +kernel
  rw [out] at answer
  change some (pack 3 7) = some result at answer
  cases answer
  exact search

theorem rejected : Agrees (restrict (reject.after (.value 18446744073709551615) 18446744073709551615))
    (call (reject.after (.value 18446744073709551615) 18446744073709551615)) 96 Search.budget 4294967295 := by
  have a : Start reject (regs 5 7) := ⟨rfl,rfl,rfl,rfl,rfl,rfl⟩
  obtain ⟨result,answer,_,_,search,_⟩ := compose a (fun p => False.elim ((by decide : ¬(input 5 (by decide)).ok) p)) 0
  change some 18446744073709551615 = some result at answer
  cases answer
  exact search

example : execute smaller (regs 1 4) = .value (pack 1 5) := by decide +kernel
#print axioms growing
#print axioms rejected
end Line.Edit.Trials
