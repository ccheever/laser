-- @ref LLP 0049.017.010.003#small-embedding
import Continue
namespace ArmBlock.Link
open Laser.Portable

-- The independent caller reader and leaf decoder must agree on each
-- concrete word. Never reinterpret a W move as a full register copy.
def action : CallOp → Option Action
  | .move d a => some (.copyWide d a)
  | .offset d a k => some (.add true d a (.imm k))
  | _ => none

theorem projects {op act} (h : action op = some act) (s : Cpu) (e : Env)
    (pc bottom : Nat) :
    localStep bottom s op =
      (exec e pc s.regs act).map (fun regs => {s with regs}) := by
  cases op <;> simp [action] at h <;> subst act <;> rfl

def agrees (op : CallOp) (word : Nat) : Bool :=
  op.check linkedEntries 0 word false &&
  match action op, decode 0 word with
  | some a, some (.act b) => decide (a = b)
  | _, _ => false

theorem checkedStep {op word} (ok : agrees op word = true) (s : Cpu) (e : Env)
    (pc bottom : Nat) :
    op.check linkedEntries 0 word false = true ∧
    ∃ a, action op = some a ∧ decode 0 word = some (.act a) ∧
      localStep bottom s op =
        (exec e pc s.regs a).map (fun regs => {s with regs}) := by
  unfold agrees at ok
  obtain ⟨legal,h⟩ := (Bool.and_eq_true _ _).mp ok
  refine ⟨legal,?_⟩
  split at h
  · rename_i a b ha hb
    have eq : a = b := of_decide_eq_true h
    subst b
    exact ⟨a,ha,hb,projects ha s e pc bottom⟩
  · contradiction

#print axioms checkedStep

-- Check all movable operations on this caller, including aliased ADD.
def movesAgree :=
  caller.ops.length == caller.bytes/4 &&
  (caller.ops.zip caller.words).all fun (op,w) =>
    (action op).isNone || agrees op w

theorem mirrored : movesAgree = true ∧
    agrees (.move 1 3) 0xaa0303e1 = true ∧
    agrees (.offset 2 2 4) 0x91001042 = true ∧
    agrees (.move 1 3) 0x2a0303e1 = false ∧
    agrees (.move 19 3) 0xaa0303f3 = false := by decide +kernel

-- Outside the intersection. Legal leaf shifts include 32 and 63.
theorem shifts : [0,31,32,63].all (fun k =>
    decide (decode 0 (0xaa030021 + k*1024) = some (.act (.orShift 1 1 3 k)))) = true := by
  decide +kernel

#print axioms projects
#print axioms mirrored
#print axioms shifts
end ArmBlock.Link
