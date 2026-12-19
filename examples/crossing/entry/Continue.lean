-- @ref LLP 0049.017.010.002#revised-experiment
import Carry
namespace ArmBlock.Link
open Laser.Portable

-- Remaining operations, current PC and actual CPU at the cut.
-- The final observation includes the restored link and caller frame.
def Continues (bottom : Nat) (area : Area) (entries : List LinkedEntry) (pc : Nat)
    (xs : List CallOp) (s : Cpu) (lr : Nat) (P : Cpu → Prop) :=
  ∃ t log, Goes bottom area entries pc xs s lr t log ∧ scratch.kept s.regs t.regs ∧ P t

variable {bottom pc lr : Nat} {area : Area} {entries : List LinkedEntry}
  {w : Writes} {xs : List CallOp} {s i u : Cpu} {a : LinkedEntry} {P : Cpu → Prop}

def invokes (xs : List CallOp) (a : LinkedEntry) :=
  xs = lead xs ++ .branch true a.symbol :: after xs ∧ (lead xs).all writable = true

def returned (t : Cpu) (addr : Nat) :=
  t.regs.r 30 = addr ∧ t.regs.r 0 = 0

-- A valid link alone cannot justify resuming after a failed call.
example (t : Cpu) (addr : Nat) (ok : returned t addr) :
    (t.set 0 1).regs.r 30 = addr ∧ ¬ returned (t.set 0 1) addr := by
  exact ⟨ok.1,fun h => (by decide : 1 ≠ 0) h.2⟩

-- A witness of an actual invocation must precede the continuation.
-- This folds one step regardless of the number of remaining calls.
theorem nextCall (shape : invokes xs a) (ha : a ∈ entries)
    (entry : enter bottom pc xs s = some i) (align : i.sp%16 = 0)
    (call : Leaf area a i u w) (ret : returned u (returnPc pc xs)) (kept : scratch.kept i.regs u.regs)
    (rest : Continues bottom area entries (returnPc pc xs) (after xs) u lr P) :
    Continues bottom area entries pc xs s lr P := by
  obtain ⟨r,h,rfl⟩ := Option.map_eq_some_iff.mp entry
  obtain ⟨t,log,path,preserved,post⟩ := rest
  have k := (segmentKept shape.2 h).chain
    (scalarSet (d:=30) (by decide) (returnPc pc xs))
  refine ⟨t,w::log,?_,(k.chain kept).chain preserved,post⟩
  rw [shape.1]
  exact .localOps h (.invoke ha align call ret.1 ret.2 path)

def tails (xs : List CallOp) (a : LinkedEntry) :=
  xs = lead xs ++ [.branch false a.symbol] ∧ (lead xs).all writable = true

theorem lastCall (shape : tails xs a) (ha : a ∈ entries)
    (pre : segment bottom s (lead xs) = some i) (align : i.sp%16 = 0)
    (call : Leaf area a i u w) (link : u.regs.r 30 = lr)
    (kept : scratch.kept i.regs u.regs) (post : P u) :
    Continues bottom area entries pc xs s lr P := by
  refine ⟨u,[w],?_,(segmentKept shape.2 pre).chain kept,post⟩
  rw [shape.1,← link]
  exact .localOps pre (.tail ha align call)

#print axioms nextCall
#print axioms lastCall
end ArmBlock.Link
