import SDscan.Split.HelperIdent.ContextData

/-! [inferred] Check the live register/home interfaces and actual CFG edges.
The macro rows deliberately assert no machine result; separate proofs must
establish their safe located executions and their output interfaces.
-- @ref LLP 0002.003#34-producers — keep finite checks separate from execution correctness.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def ordinaryForm (index : Nat) : Bool :=
  let i := Typing.instruction index
  (SPromote.Static.effects i).isSome && SClean.RegisterPath.noWriteback i &&
  (match i with
   | .memory _ size rt rn mode =>
     decide (size ≠ .q ∧ rt.toNat < 31 ∧ rn.toNat < 31) &&
     (if rn = 6 then match mode with
       | .offset off => decide (size = .x ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧
           ¬ (8384 ≤ off.toNat ∧ off.toNat < 8976) ∧
           ((2224 ≤ off.toNat ∧ off.toNat < 2816) → off.toNat ∈ privateHomes))
       | _ => false
      else decide (rt ≠ 30))
   | .pair .. | .literal .. => false
   | _ => true)

def carry (index point : Nat) : Bool :=
  (row point).live.all (fun q => (definitions index).contains q || (row index).live.contains q) &&
  (row point).homes.all (fun q => (homeDefinitions index).contains q || (row index).homes.contains q)

def check (index : Nat) : Bool :=
  !(row index).reachable ||
    (row index).live.all (fun q => decide (q < 31 ∨ q = 32)) &&
    (row index).homes.all (privateHomes.contains) &&
    (uses index).all (row index).live.contains && (homeUses index).all (row index).homes.contains &&
    (if gate index || atCall index then true else ordinaryForm index) &&
    decide ((row index).next = next index) &&
    (row index).next.all (fun point => decide (point < 4359) && (row point).reachable && carry index point) &&
    (if (row index).next.isEmpty then exitLive.all (row index).live.contains else true) &&
    (if atCall index then (row (index+1)).live.all (fun q => !atClobbers.contains q) &&
      (row (index+1)).homes.all (fun offset => offset == 2288) else true) &&
    (if gate index then [2195,2245].all (fun point => (row point).homes.isEmpty &&
      (row point).live.all (fun q => decide (q = 6 ∨ q = 29 ∨ q = 9 ∨ q = 10 ∨ q = 11 ∨ q = 12 ∨ q = 13 ∨
        q = 14 ∨ q = 15 ∨ (19 ≤ q ∧ q < 29)))) else true)

def chunkCheck (chunk : Nat) : Bool := (List.range (min 64 (4359-64*chunk))).all (fun j => check (64*chunk+j))

#eval IO.println s!"Context liveness failures: {((List.range 4359).filter (fun i => !check i))}"
end SDscan.Split.HelperIdent.Contextual
