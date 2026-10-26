import S4Homes.Recipe.R1.Lowered.F17
import S4Homes.R1.Lowered

-- @ref LLP 0002.003#34-producers — combine independently kernel-checked function data.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def lexerSymbolic : BuildState :=
  appendFunction lexerLowered00 (appendFunction lexerLowered01 (appendFunction lexerLowered02 (appendFunction lexerLowered03 (appendFunction lexerLowered04 (appendFunction lexerLowered05 (appendFunction lexerLowered06 (appendFunction lexerLowered07 (appendFunction lexerLowered08 (appendFunction lexerLowered09 (appendFunction lexerLowered10 (appendFunction lexerLowered11 (appendFunction lexerLowered12 (appendFunction lexerLowered13 (appendFunction lexerLowered14 (appendFunction lexerLowered15 (appendFunction lexerLowered16 (appendFunction lexerLowered17 ({ fresh := lexerLowered17.fresh }))))))))))))))))))

theorem lowerProgram_from_root (p : Program) (candidate : AllocationCandidate) (root : Function)
    (h : p.function p.entry.function = .ok root) :
    S4Homes.recipeProgram atomicWide p candidate = S4Homes.recipeFunctions atomicWide p candidate
      (root :: p.functions.filter (fun fn => fn.name != p.entry.function)) 0 := by
  unfold S4Homes.recipeProgram fromIR
  rw [h]
  rfl

theorem lexer_root : lexerS3.function lexerS3.entry.function = .ok LaserFragment.fn_935 :=
  S4Homes.R1.lexer_root

theorem lexer_others : lexerS3.functions.filter (fun fn => fn.name != lexerS3.entry.function) = [
LaserFragment.fn_950, LaserFragment.fn_942, LaserFragment.fn_944, LaserFragment.fn_939, LaserFragment.fn_940, LaserFragment.fn_948, LaserFragment.fn_933, LaserFragment.fn_943, LaserFragment.fn_945, LaserFragment.fn_949, LaserFragment.fn_937, LaserFragment.fn_938, LaserFragment.fn_946, LaserFragment.fn_947, LaserFragment.fn_941, LaserFragment.fn_951, LaserFragment.fn_934] :=
  S4Homes.R1.lexer_others

theorem lowerFunctions_step {p : Program} {candidate : AllocationCandidate} {fn : Function}
    {fresh : Nat} {head : BuildState}
    (h : S4Homes.recipeFunctionState atomicWide p candidate fn fresh = .ok head) (rest : List Function) :
    S4Homes.recipeFunctions atomicWide p candidate (fn :: rest) fresh = (do
      let tail ← S4Homes.recipeFunctions atomicWide p candidate rest head.fresh
      return appendFunction head tail) := by
  rewrite [S4Homes.recipeFunctions, h]
  rfl

theorem lexer_lowered : S4Homes.recipeProgram atomicWide lexerS3 lexerAllocation = .ok lexerSymbolic := by
  rewrite [lowerProgram_from_root lexerS3 lexerAllocation LaserFragment.fn_935 lexer_root, lexer_others]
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
    lexerS3.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = false :=
  S4Homes.R1.lexer_no_lanes

#print axioms lexer_lowered
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
