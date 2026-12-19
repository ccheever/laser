-- @ref LLP 0049.017.011#moving-data-across-branches
import CompareBlocks

namespace ArmBlock.Region.Report

-- Diagnostics only. Flatten in tree order with word PCs, preserving
-- both arms even when only one arm is feasible for a particular input.
inductive Node where
  | exit (j : Nat)
  | action (op : Op)
  | flag (c : Cond)
  | zero (a : Nat)
  deriving DecidableEq

abbrev Located := List (Nat × Node)

def trace (code : Path.Code) (port : MapPC) : Nat → Nat → Except String Located
  | 0, i => .error s!"budget exhausted at word {i}"
  | n+1, i => do
    let go := fun j => match port j with
      | some p => .ok [(j,Node.exit p)]
      | none => trace code port n j
    match code[i]? with
    | none => .error s!"outside body at word {i}"
    | some none => .error s!"decode failed at word {i}"
    | some (some op) =>
      match op with
      | .jump k => go k
      | .branch c k => return (i,.flag c) :: ((← go k) ++ (← go (i+1)))
      | .zero a k => return (i,.zero a) :: ((← go k) ++ (← go (i+1)))
      | .nonzero a k => return (i,.zero a) :: ((← go (i+1)) ++ (← go k))
      | op =>
        if !Route.stable op then .error s!"unsupported operation at word {i}"
        else return (i,.action op) :: (← go (i+1))

def locate (ws : Words) (p : Nat × Node) : String :=
  match p.2 with
  | .exit j => s!"exit {p.1} mapped to {j}"
  | _ => s!"word {p.1} ({ws[p.1]?.getD 0})"

def explain (l r : Words) (ps : Ports) (n i j : Nat) :=
  match trace (Path.decodeAll l) (source ps) n i, trace (Path.decodeAll r) (target ps) n j with
  | .error msg, _ => "source " ++ msg
  | _, .error msg => "target " ++ msg
  | .ok xs,.ok ys =>
    match (xs.zip ys).find?
        (fun (p : (Nat × Node) × (Nat × Node)) => decide (p.1.2 ≠ p.2.2)) with
    | some (a,b) => s!"first difference at source {locate l a}, target {locate r b}"
    | none => "no difference located"

def issues (l r : Words) (ps : Ports) (n : Nat) : List String :=
  if (ps.map Prod.fst).Nodup then
    (pending l r ps n).map fun (i,j,_) => s!"{i} -> {j}, {explain l r ps n i j}"
  else ["duplicate source boundary"]

end ArmBlock.Region.Report
