import SClean.Split.Memory.Cleanup.OriginsForms

/-!
[inferred] Ordinary and control pairs propagate the precise checked link
facts independently of scalar liveness. This relation describes saved code
pointers without requiring their raw payloads to agree.
-- @ref LLP 0002.003#34-producers — propagate return origins across source-selected cleanup pairs.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem ordinary_origins (leftOrigin rightOrigin : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (row : Demand.Row) (source target : Arm64.State) (instruction : Instr) (next : Option Instr)
    (values result : Symbolic.Pair) (checked : Symbolic.pairedOrdinary instruction next values = some result)
    (sourceOrdinary : Links.ordinary instruction = true)
    (targetOrdinary : ∀ candidate ∈ next.toList, Links.ordinary candidate = true)
    (sourcePure : PureForms.check instruction = true) (targetPure : ∀ candidate ∈ next.toList, PureForms.check candidate = true)
    (sourceBase : source.x 6 = frame) (targetBase : target.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (names : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (left : LinksSound.Holds leftOrigin frame facts source) (right : LinksSound.Holds rightOrigin frame facts target)
    (edge : Links.edgeCheck facts row instruction = true) (successor : Nat × Nat) (member : successor ∈ (Demand.Row.successors row)) :
    (Links.atRow successor.1 successor.2).reachable = true ∧
      LinksSound.Holds leftOrigin frame (Links.atRow successor.1 successor.2) (Arm64.exec instruction source) ∧
      LinksSound.Holds rightOrigin frame (Links.atRow successor.1 successor.2) (JointInterpretation.optional next target) := by
  obtain ⟨leftValues,rightValues,leftRun,rightRun⟩ := paired_runs instruction next values result checked
  have leftAfter := ordinary_holds leftOrigin frame facts source instruction values.source leftValues leftRun sourceOrdinary sourcePure sourceBase nowrap names left
  have rightAfter : LinksSound.Holds rightOrigin frame facts (JointInterpretation.optional next target) := by
    cases next with
    | none => exact right
    | some candidate =>
      exact ordinary_holds rightOrigin frame facts target candidate values.target rightValues rightRun
        (targetOrdinary candidate (by simp)) (targetPure candidate (by simp)) targetBase nowrap names right
  apply JointOrigins.edge leftOrigin rightOrigin frame facts row instruction _ _ edge ?_ ?_ successor member
  · intro q tag known
    rw [ordinary_after facts row instruction values.source leftValues leftRun sourceOrdinary q] at known
    exact leftAfter q tag known
  · intro q tag known
    rw [ordinary_after facts row instruction values.source leftValues leftRun sourceOrdinary q] at known
    exact rightAfter q tag known

theorem noncall_origins (leftOrigin rightOrigin : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (row : Demand.Row) (source target : Arm64.State) (instruction : Instr) (next : Option Instr)
    (control : ControlRows.NonCall instruction) (targetControl : ∀ candidate ∈ next.toList, ControlRows.NonCall candidate)
    (left : LinksSound.Holds leftOrigin frame facts source) (right : LinksSound.Holds rightOrigin frame facts target)
    (edge : Links.edgeCheck facts row instruction = true) (successor : Nat × Nat) (member : successor ∈ (Demand.Row.successors row)) :
    (Links.atRow successor.1 successor.2).reachable = true ∧
      LinksSound.Holds leftOrigin frame (Links.atRow successor.1 successor.2) (Arm64.exec instruction source) ∧
      LinksSound.Holds rightOrigin frame (Links.atRow successor.1 successor.2) (JointInterpretation.optional next target) := by
  have leftAfter := noncall_origin leftOrigin frame facts source instruction control left
  have rightAfter : LinksSound.Holds rightOrigin frame facts (JointInterpretation.optional next target) := by
    cases next with
    | none => exact right
    | some candidate => exact noncall_origin rightOrigin frame facts target candidate (targetControl candidate (by simp)) right
  apply JointOrigins.edge leftOrigin rightOrigin frame facts row instruction _ _ edge ?_ ?_ successor member
  · intro q tag known
    rw [noncall_after facts row instruction control q] at known
    exact leftAfter q tag known
  · intro q tag known
    rw [noncall_after facts row instruction control q] at known
    exact rightAfter q tag known

theorem adr_origins (leftOrigin rightOrigin : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (row : Demand.Row) (source target : Arm64.State) (destination : Fin 31) (leftOffset rightOffset : Addr)
    (ordinary : destination.val ≠ 30)
    (names : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (left : LinksSound.Holds leftOrigin frame facts source) (right : LinksSound.Holds rightOrigin frame facts target)
    (edge : Links.edgeCheck facts row (.adr false (Recipe.reg destination) leftOffset) = true)
    (successor : Nat × Nat) (member : successor ∈ (Demand.Row.successors row)) :
    (Links.atRow successor.1 successor.2).reachable = true ∧
      LinksSound.Holds leftOrigin frame (Links.atRow successor.1 successor.2) (Arm64.exec (.adr false (Recipe.reg destination) leftOffset) source) ∧
      LinksSound.Holds rightOrigin frame (Links.atRow successor.1 successor.2) (Arm64.exec (.adr false (Recipe.reg destination) rightOffset) target) := by
  apply JointOrigins.edge leftOrigin rightOrigin frame facts row (.adr false (Recipe.reg destination) leftOffset) _ _ edge ?_ ?_ successor member
  · exact SPromote.AdrBoundary.origin leftOrigin frame facts (LinksSound.row row) source destination leftOffset ordinary names left
  · exact SPromote.AdrBoundary.origin rightOrigin frame facts (LinksSound.row row) target destination rightOffset ordinary names right

#print axioms ordinary_origins
#print axioms noncall_origins
#print axioms adr_origins
end SClean.Split.Memory.Cleanup
