import S4V2R.V2.Stage.Lowered.F17
import S4Homes.R1.Lowered

-- @ref LLP 0002.003#34-producers — combine independently kernel-checked function data.
namespace S4V2R.V2.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerSymbolic : BuildState :=
  S4Homes.appendFunction lexerLowered00 (S4Homes.appendFunction lexerLowered01 (S4Homes.appendFunction lexerLowered02 (S4Homes.appendFunction lexerLowered03 (S4Homes.appendFunction lexerLowered04 (S4Homes.appendFunction lexerLowered05 (S4Homes.appendFunction lexerLowered06 (S4Homes.appendFunction lexerLowered07 (S4Homes.appendFunction lexerLowered08 (S4Homes.appendFunction lexerLowered09 (S4Homes.appendFunction lexerLowered10 (S4Homes.appendFunction lexerLowered11 (S4Homes.appendFunction lexerLowered12 (S4Homes.appendFunction lexerLowered13 (S4Homes.appendFunction lexerLowered14 (S4Homes.appendFunction lexerLowered15 (S4Homes.appendFunction lexerLowered16 (S4Homes.appendFunction lexerLowered17 ({ fresh := lexerLowered17.fresh }))))))))))))))))))

theorem lowerProgram_from_root (p : Program) (candidate : AllocationCandidate) (root : Function)
    (h : p.function p.entry.function = .ok root) :
    S4Homes.recipeProgram atomicWide p candidate = S4Homes.recipeFunctions atomicWide p candidate
      (root :: p.functions.filter (fun fn => fn.name != p.entry.function)) 0 := by
  unfold S4Homes.recipeProgram fromIR
  rw [h]
  rfl

theorem lexer_root : program.function program.entry.function = .ok S4Shape.V2.compilationRoot :=
  by snapshot_rfl

theorem lexer_others : program.functions.filter (fun fn => fn.name != program.entry.function) = [
LaserFragment.fn_950, LaserFragment.fn_942, LaserFragment.fn_944, LaserFragment.fn_939, LaserFragment.fn_940, LaserFragment.fn_948, S4Shape.V2.compilationEmit, LaserFragment.fn_943, S4Shape.V2.compilationIdent, LaserFragment.fn_949, LaserFragment.fn_937, LaserFragment.fn_938, LaserFragment.fn_946, LaserFragment.fn_947, LaserFragment.fn_941, LaserFragment.fn_951, S4Shape.V2.compilationScan] :=
  by snapshot_rfl

theorem lowerFunctions_step {p : Program} {candidate : AllocationCandidate} {fn : Function}
    {fresh : Nat} {head : BuildState}
    (h : S4Homes.recipeFunctionState atomicWide p candidate fn fresh = .ok head) (rest : List Function) :
    S4Homes.recipeFunctions atomicWide p candidate (fn :: rest) fresh = (do
      let tail ← S4Homes.recipeFunctions atomicWide p candidate rest head.fresh
      return S4Homes.appendFunction head tail) := by
  rewrite [S4Homes.recipeFunctions, h]
  rfl

theorem lexer_lowered : S4Homes.recipeProgram atomicWide program allocation = .ok lexerSymbolic := by
  rewrite [lowerProgram_from_root program allocation S4Shape.V2.compilationRoot lexer_root, lexer_others]
  rewrite [lowerFunctions_step lexerLowered00_eq, lowerFunctions_step lexerLowered01_eq,
    lowerFunctions_step lexerLowered02_eq, lowerFunctions_step lexerLowered03_eq,
    lowerFunctions_step lexerLowered04_eq, lowerFunctions_step lexerLowered05_eq,
    lowerFunctions_step lexerLowered06_eq, lowerFunctions_step lexerLowered07_eq,
    lowerFunctions_step lexerLowered08_eq, lowerFunctions_step lexerLowered09_eq,
    lowerFunctions_step lexerLowered10_eq, lowerFunctions_step lexerLowered11_eq,
    lowerFunctions_step lexerLowered12_eq, lowerFunctions_step lexerLowered13_eq,
    lowerFunctions_step lexerLowered14_eq, lowerFunctions_step lexerLowered15_eq,
    lowerFunctions_step lexerLowered16_eq, lowerFunctions_step lexerLowered17_eq,
    S4Homes.recipeFunctions]
  rfl

theorem lexer_no_lanes :
    program.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = false :=
  by decide +kernel

#print axioms lexer_lowered
end S4V2R.V2.Stage
