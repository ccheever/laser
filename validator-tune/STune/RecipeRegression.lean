import SClean.Image

/-!
[observed] The original experimental result-routing helper can retarget MOVK,
which implicitly reads its destination. A concrete ISA counterexample rejects
that local interface; this package's producer excludes such retargeting.
-- @ref LLP 0002.003#34-producers — differential tests do not replace checked instruction semantics.
-/
namespace STune.RecipeRegression
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def source : List Arm64.Instr := (List.range 5).map fun i =>
  (SClean.bundle.code[(3390+i)/64]?.getD #[])[(3390+i)%64]?.getD (.branch false 0)

def rejected : Arm64.Instr := .moveWide .x64 .movk 15 65535 48

def execute (code : List Arm64.Instr) (state : Arm64.State) : Arm64.State :=
  code.foldl (fun s i => Arm64.exec i s) state

theorem source_sets_all_bits : (execute source {}).x 15 = 18446744073709551615 := by decide +kernel

theorem retargeted_movk_keeps_wrong_low_bits : (Arm64.exec rejected {}).x 15 = 18446462598732840960 := by decide +kernel

theorem counterexample : (execute source {}).x 15 ≠ (Arm64.exec rejected {}).x 15 := by decide +kernel

#print axioms counterexample
end STune.RecipeRegression
