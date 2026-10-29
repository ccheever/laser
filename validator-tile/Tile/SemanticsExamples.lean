import Tile.Interchange

namespace Tile.SemanticsExamples

open Scalar IR

-- These concrete computations are kernel-checked, not native_decide oracles.
example : add32 0x3f800000 0x33800000 = 0x3f800000 := by decide +kernel
example : add32 0x3f800001 0x33800000 = 0x3f800002 := by decide +kernel
example : add32 0x80000000 0x80000000 = 0x80000000 := by decide +kernel
example : add32 0x3f800000 0xbf800000 = 0 := by decide +kernel
example : add32 0x7f800000 0xff800000 = 0x7fc00000 := by decide +kernel
example : mul32 1 0x3f000000 = 0 := by decide +kernel
example : mul32 3 0x3f000000 = 2 := by decide +kernel
example : mul32 0x80000000 0x7f800000 = 0x7fc00000 := by decide +kernel
example : mul32 0x7f7fffff 0x40000000 = 0x7f800000 := by decide +kernel
example : add32 (mul32 0x3f800001 0x3f800001) 0xbf800002 = 0 := by decide +kernel
example : div32 0x3f800000 0x40400000 = 0x3eaaaaab := by decide +kernel
example : div32 0x80000000 0x3f800000 = 0x80000000 := by decide +kernel
example : div32 0 0 = 0x7fc00000 := by decide +kernel
example : max32 0x80000000 0 = 0 ∧ max32 0x80000000 0x80000000 = 0x80000000 := by decide +kernel
example : halfTo32 0x7c01 = 0x7f802000 ∧ toHalf 0x7f800001 = 0x7c01 := by decide +kernel
example : halfTo32 1 = 0x33800000 ∧ toHalf 0x33000000 = 0 := by decide +kernel
example : toHalf 0x477ff000 = 0x7c00 := by decide +kernel
example : toBfloat 0x3f808000 = 0x3f80 ∧ toBfloat 0x3f818000 = 0x3f82 := by decide +kernel
example : convert (.word .f16 0x7c01) .f16 = .ok (.word .f16 0x7c01) := by rfl
example : convert (.word .f32 0x7f800000) .i32 = .ok (.word .i32 0x7fffffff) := by rfl
example : convert (.word .f32 0xff800000) .u8 = .ok (.word .u8 0) := by rfl
example : binary .add (.word .i32 0x7fffffff) (.word .i32 1) = .ok (.word .i32 0x80000000) := by rfl
example : binary .div (.word .i32 0xfffffff9) (.word .i32 3) = .ok (.word .i32 0xfffffffe) := by rfl
example : binary .div (.word .i32 0x80000000) (.word .i32 0xffffffff) = .ok (.word .i32 0x80000000) := by rfl
example : binary .div (.word .i32 1) (.word .i32 0) = .error "E_DIV_ZERO" := by rfl

def fill : Kernel :=
  ⟨(1,2), [⟨"C", .i32, (1,3), some (1,2), List.replicate 3 (.word .i32 0)⟩],
    .letTile "x" (.splat (1,2) (.word .i32 7))
      (.store "C" (.var "pid0", .mul (.var "pid1") (.const 2)) "x" true .done)⟩

def fillRun : Successful fill "C" (1,3) (1,2) where
  rows_positive := by decide
  cols_positive := by decide
  grid := by decide +kernel
  cells := fun _ => .word .i32 7
  evaluated := by
    intro p hp
    rcases p with ⟨pm,pn,i,j⟩
    obtain ⟨hm,hn,hi,hj,_⟩ := hp
    change pm < 1 at hm
    change pn < 2 at hn
    change i < 1 at hi
    change j < 2 at hj
    have hm0 : pm = 0 := by omega
    have hi0 : i = 0 := by omega
    subst pm
    subst i
    have hn01 : pn = 0 ∨ pn = 1 := by omega
    have hj01 : j = 0 ∨ j = 1 := by omega
    rcases hn01 with h | h <;> subst pn <;>
      rcases hj01 with h | h <;> subst j <;> rfl

example : evalKernel fill = .ok [("C", List.replicate 3 (.word .i32 7))] := by rfl

example : ∃ p v, Writes fill "C" (1,3) (1,2) p 0 2 v ∧
    outputAt fill "C" (1,3) (1,2) 0 2 = .ok v ∧
    ∀ q w, Writes fill "C" (1,3) (1,2) q 0 2 w → q = p ∧ w = v :=
  whole_kernel_exactly_once fillRun (by decide) (by decide)

example (initial : OutputBuffer) :
    execute (1,3) (1,2) fillRun.cells [(0,0),(0,1)] initial =
      execute (1,3) (1,2) fillRun.cells [(0,1),(0,0)] initial :=
  program_order_independent fillRun initial (List.Perm.swap ..)

-- Also usable directly in the Lean REPL, independent of the file driver.
#eval evalKernel fill

end Tile.SemanticsExamples
