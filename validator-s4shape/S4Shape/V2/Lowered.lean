import S4Shape.V2.Lowered.F17

-- @ref LLP 0002.003#34-producers — combine independently kernel-checked function data.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def shapeSymbolic : BuildState :=
  appendFunction shapeLowered00 (appendFunction shapeLowered01 (appendFunction shapeLowered02 (appendFunction shapeLowered03 (appendFunction shapeLowered04 (appendFunction shapeLowered05 (appendFunction shapeLowered06 (appendFunction shapeLowered07 (appendFunction shapeLowered08 (appendFunction shapeLowered09 (appendFunction shapeLowered10 (appendFunction shapeLowered11 (appendFunction shapeLowered12 (appendFunction shapeLowered13 (appendFunction shapeLowered14 (appendFunction shapeLowered15 (appendFunction shapeLowered16 (appendFunction shapeLowered17 ({ fresh := shapeLowered17.fresh }))))))))))))))))))

theorem lowerProgram_from_root (p : Program) (candidate : AllocationCandidate) (root : Function)
    (h : p.function p.entry.function = .ok root) :
    lowerProgram p candidate = lowerFunctions p candidate
      (root :: p.functions.filter (fun fn => fn.name != p.entry.function)) 0 := by
  unfold lowerProgram fromIR
  rw [h]
  rfl

theorem shape_root : compilationProgram.function compilationProgram.entry.function = .ok compilationRoot := by
  snapshot_rfl

theorem shape_others : compilationProgram.functions.filter (fun fn => fn.name != compilationProgram.entry.function) = [
LaserFragment.fn_950, LaserFragment.fn_942, LaserFragment.fn_944, LaserFragment.fn_939, LaserFragment.fn_940, LaserFragment.fn_948, compilationEmit, LaserFragment.fn_943, compilationIdent, LaserFragment.fn_949, LaserFragment.fn_937, LaserFragment.fn_938, LaserFragment.fn_946, LaserFragment.fn_947, LaserFragment.fn_941, LaserFragment.fn_951, compilationScan] := by
  snapshot_rfl

theorem lowerFunctions_step {p : Program} {candidate : AllocationCandidate} {fn : Function}
    {fresh : Nat} {head : BuildState}
    (h : lowerFunctionState p candidate fn fresh = .ok head) (rest : List Function) :
    lowerFunctions p candidate (fn :: rest) fresh = (do
      let tail ← lowerFunctions p candidate rest head.fresh
      return appendFunction head tail) := by
  rewrite [lowerFunctions, h]
  rfl

theorem shape_lowered : lowerProgram compilationProgram checkedAllocation = .ok shapeSymbolic := by
  rewrite [lowerProgram_from_root compilationProgram checkedAllocation compilationRoot shape_root, shape_others]
  rewrite [lowerFunctions_step shapeLowered00_eq, lowerFunctions_step shapeLowered01_eq,
    lowerFunctions_step shapeLowered02_eq, lowerFunctions_step shapeLowered03_eq,
    lowerFunctions_step shapeLowered04_eq, lowerFunctions_step shapeLowered05_eq,
    lowerFunctions_step shapeLowered06_eq, lowerFunctions_step shapeLowered07_eq,
    lowerFunctions_step shapeLowered08_eq, lowerFunctions_step shapeLowered09_eq,
    lowerFunctions_step shapeLowered10_eq, lowerFunctions_step shapeLowered11_eq,
    lowerFunctions_step shapeLowered12_eq, lowerFunctions_step shapeLowered13_eq,
    lowerFunctions_step shapeLowered14_eq, lowerFunctions_step shapeLowered15_eq,
    lowerFunctions_step shapeLowered16_eq, lowerFunctions_step shapeLowered17_eq,
    lowerFunctions]
  rfl

#print axioms shape_lowered
end S4Shape.V2
