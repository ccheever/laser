import SShape.Certificate

/-! [inferred] Recheck the physical map separately from the source-trace
emission map: a whole pure CFG emits at its entry, not at each old branch.
Universal execution lifting remains in the split rows.
-- @ref LLP 0002.003#34-producers — derive all per-site facts from typed words.
-/
namespace SShape.Checker
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def relocated (i : Nat) : Instr := match source i with
  | .branch link off => .branch link (displacement i off)
  | .branchCond cond off => .branchCond cond (displacement i off)
  | .compareBranch w nz r off => .compareBranch w nz r (displacement i off)
  | .testBranch nz r bit off => .testBranch nz r bit (displacement i off)
  | .adr false r off => .adr false r (displacement i off)
  | instruction => instruction

def next (i : Nat) (instruction : Instr) : List Nat :=
  let dest := fun off : Addr => (BitVec.ofNat 64 (4*i)+off).toNat/4
  match instruction with
  | .branch false off => [dest off]
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off => [i+1,dest off]
  | .branchReg .. => []
  | _ => if i+1 < 4419 then [i+1] else []

def physicalWidth (i : Nat) : Bool :=
  if 76 ≤ i && i < 91 then decide (i < 84)
  else match macroAt i with
  | some m => decide (i < m.start+(m.targetStop-m.targetStart))
  | none => true

def expectedEmissions (i : Nat) : List Nat :=
  if 76 ≤ i && i < 91 then
    if i == 76 then [point 76,point 76+1]
    else if i == 80 then (List.range 4).map (point 76+2+·)
    else if i == 88 then [point 76+6,point 76+7]
    else []
  else match macroAt i with
  | some m => if i == m.start then (List.range (m.targetStop-m.targetStart)).map (m.targetStart+·) else []
  | none => [point i]

def enters (i destination : Nat) : Bool :=
  (proposal.macros.toList.all fun m =>
    !decide (m.start < destination ∧ destination < m.stop) || decide (m.start ≤ i ∧ i < m.stop)) &&
  (!decide (76 < destination ∧ destination < 91) || decide (76 ≤ i ∧ i < 91))

def subset (a b : List Nat) : Bool := a.all b.contains

def check (i : Nat) : Bool :=
  let r := row i
  let summary := STune.Checker.effects (source i)
  decide (r.index = i ∧ r.point = point i ∧ r.width = physicalWidth i ∧
    point i ≤ 4359 ∧ point (i+1) = point i+(if r.width then 1 else 0) ∧
    r.emissions = expectedEmissions i ∧ r.successors = next i (source i)) &&
  r.emissions.all (fun j => decide (j < 4359)) &&
  (r.successors.all fun j => decide (j < 4419) && enters i j) &&
  (match summary with
   | none => false
   | some (uses,defs) => subset uses r.live &&
     (if r.successors.isEmpty then subset (STune.Checker.exitLive.filter (fun q => q ∉ defs)) r.live
      else r.successors.all (fun j => subset ((row j).live.filter (fun q => q ∉ defs)) r.live))) &&
  (if macroAt i |>.isSome then true else if 76 ≤ i && i < 91 then true
   else decide (target (point i) = relocated i))

def chunk (b : Nat) : Bool :=
  (List.range (min 64 (4419-64*b))).all (fun j => check (64*b+j))

end SShape.Checker
