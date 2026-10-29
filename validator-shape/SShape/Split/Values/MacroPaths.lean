import SShape.Split.Values.Asm

/-!
[inferred] The nine ordered input classes cover every 64-bit input. The
quotation proposes short literal source paths; universal state equations
and actual instruction lookups are checked independently below.
-- @ref LLP 0002.003#34-producers — quote bounded data rather than expanding a computed whole-program trace.
-/
namespace SShape.Split.Values.MacroPaths
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

abbrev Plan := List (Nat × Instr)

def lower (band : Nat) : Nat := [0,48,58,65,91,95,96,97,123][band]?.getD 0
def upper (band : Nat) : Nat := [48,58,65,91,95,96,97,123,18446744073709551616][band]?.getD 0

def Guard (x : Addr) (band : Nat) : Prop := lower band ≤ x.toNat ∧ x.toNat < upper band

def choose (x : Addr) : Nat :=
  if x.toNat < 48 then 0 else if x.toNat < 58 then 1 else
  if x.toNat < 65 then 2 else if x.toNat < 91 then 3 else
  if x.toNat < 95 then 4 else if x.toNat < 96 then 5 else
  if x.toNat < 97 then 6 else if x.toNat < 123 then 7 else 8

theorem choose_bound (x : Addr) : choose x < 9 := by
  unfold choose
  repeat' first | split | omega

theorem choose_guard (x : Addr) : Guard x (choose x) := by
  unfold choose
  have bound := x.isLt
  repeat' split
  all_goals simp_all [Guard,lower,upper]
  all_goals omega

def proposePath (stop : Nat) : Nat → Arm64.State → Plan
  | 0,_ => []
  | fuel+1,state =>
    if state.pc = BitVec.ofNat 64 (4*stop) then [] else
    let index := state.pc.toNat/4
    let instruction := Certificate.source index
    (index,instruction)::proposePath stop fuel (Arm64.exec instruction state)

def proposed : Array (Array Plan) := Certificate.proposal.macros.map fun m =>
  (Array.range 9).map fun band => proposePath m.stop 40 (PureCases.initial m.start m.src (lower band))

syntax (name := macroPathSnapshot) "shape_value_paths%" : term
open Meta Elab Term in
@[term_elab macroPathSnapshot] unsafe def elabMacroPathSnapshot : TermElab := fun _ _ => do
  let proposed ← evalExpr (Array (Array Plan)) (mkApp (mkConst ``Array [levelZero])
    (mkApp (mkConst ``Array [levelZero]) (mkConst ``Plan))) (mkConst ``proposed)
  return toExpr proposed

def plans : Array (Array Plan) := shape_value_paths%
def plan (number band : Nat) : Plan := (plans[number]?.getD #[])[band]?.getD []
def instructions (plan : Plan) : List Instr := plan.map Prod.snd

def PCs (base : Addr) (stop : Nat) : Plan → Arm64.State → Prop
  | [],state => state.pc = base+BitVec.ofNat 64 (4*stop)
  | (index,instruction)::rest,state =>
    state.pc = base+BitVec.ofNat 64 (4*index) ∧ PCs base stop rest (Arm64.exec instruction state)

def sourceCheck (number band : Nat) : Bool :=
  let m := Certificate.proposal.macros[number]?.getD default
  (plan number band).all (fun (index,instruction) =>
    decide (m.start ≤ index ∧ index < m.stop ∧ Certificate.source index = instruction))

theorem source_checked : ∀ number : Fin 4, ∀ band : Fin 9, sourceCheck number.val band.val = true := by decide +kernel

end SShape.Split.Values.MacroPaths
