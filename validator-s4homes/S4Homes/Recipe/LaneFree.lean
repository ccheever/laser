import S4Homes.Recipe.Functions
import S4Homes.R3.LaneFree
import S4Homes.Recipe.Resolution
import Validator.Lower.FragmentV1.Simulation.Statements.SourceSubtrees
import Validator.Lower.FragmentV1.Simulation.Statements.ControlOccurrences

/-!
[inferred] Successful configured builders contain no executable lane-memory
statement. This proof needs successful syntax only; source subtrees and
control-head inversion are reused from S3 unchanged.
-- @ref LLP 0002.003#118-s4-the-route — preserve the scalar rejection boundary under the new home policy.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 FragmentV1Alloc
open R3 (LaneStatement run_bind_ok run_lift_ok)
set_option backward.isDefEq.respectTransparency false

abbrev LaneFree := R3.LaneFree

theorem statement_laneFree (ctx : Context) (stmt : Stmt) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (input output : BuildState)
    (run : (recipeStatement ctx path exits continuation stmt).run input = .ok ((), output)) : LaneFree stmt := by
  induction stmt generalizing path exits continuation input output with
  | seq first second ihFirst ihSecond =>
    rw [recipeStatement.eq_def] at run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, firstRun, run⟩ := run_bind_ok run
    obtain ⟨_, _, secondRun, _⟩ := run_bind_ok run
    exact ⟨ihFirst _ _ _ _ _ firstRun, ihSecond _ _ _ _ _ secondRun⟩
  | ite prep condition yes no ihPrep ihYes ihNo =>
    rw [recipeStatement.eq_def] at run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, prepRun, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, yesRun, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, noRun, run⟩ := run_bind_ok run
    exact ⟨ihPrep _ _ _ _ _ prepRun, ihYes _ _ _ _ _ yesRun, ihNo _ _ _ _ _ noRun⟩
  | «while» prep condition ann body ihPrep ihBody =>
    rw [recipeStatement.eq_def] at run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, prepRun, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, _, run⟩ := run_bind_ok run
    obtain ⟨_, _, bodyRun, run⟩ := run_bind_ok run
    exact ⟨ihPrep _ _ _ _ _ prepRun, ihBody _ _ _ _ _ bodyRun⟩
  | loadLane destination buffer offset check | storeLane buffer offset value check =>
    all_goals
      rw [recipeStatement.eq_def] at run
      obtain ⟨_, _, _, run⟩ := run_bind_ok run
      obtain ⟨_, _, _, run⟩ := run_bind_ok run
      obtain ⟨_, _, _, run⟩ := run_bind_ok run
      obtain ⟨_, _, _, run⟩ := run_bind_ok run
      cases run
  | _ => trivial

export R3 (laneFree_substatement)

theorem recipeFunction_laneFree {p : Program} {allocation : AllocationCandidate} {fn : Function}
    {fresh : Nat} {output : BuildState}
    (run : recipeFunctionState atomicWide p allocation fn fresh = .ok output) : LaneFree fn.body := by
  cases built : (recipeFunction atomicWide p allocation fn).run {fresh} with
  | error e => simp [recipeFunctionState, built, bind, Except.bind] at run
  | ok pair =>
    rcases pair with ⟨value, state⟩
    cases value
    unfold recipeFunction at built
    obtain ⟨layout, _, built⟩ := run_lift_ok _ _ _ _ built
    obtain ⟨types, _, built⟩ := run_lift_ok _ _ _ _ built
    obtain ⟨_, _, _, built⟩ := run_bind_ok built
    cases entry : (fn.name == p.entry.function) <;>
      simp only [entry, atomicWide, literalWide, nozeroWide, Bool.not_true, Bool.false_eq_true, ite_true, ite_false] at built
    all_goals
      obtain ⟨_, _, _, built⟩ := run_bind_ok built
      obtain ⟨_, _, _, built⟩ := run_bind_ok built
      obtain ⟨_, _, bodyRun, _⟩ := run_bind_ok built
      exact statement_laneFree _ _ _ _ _ _ _ bodyRun

theorem lane_statement_impossible {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) {stmt : Stmt} (lane : LaneStatement stmt)
    (rest : List Task) (todo : ir.todo = .stmt stmt::rest) : False := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .statement stmt := Simulation.Statements.point_eq_head _ _ _ head
  have atPath := Simulation.Statements.function_at_node sourceMember point
  obtain ⟨symbolic, _, _, _, lowered, _⟩ := static_resolution h
  obtain ⟨_, _, _, _, run, _⟩ := recipeProgram_member lowered lookup
  have free := laneFree_substatement atPath (recipeFunction_laneFree run)
  cases lane <;> exact free

#print axioms lane_statement_impossible
end Validator.Lower.FragmentV1.S4Homes.Recipe
