-- @ref LLP 0049.017.010.003#moving-machine-control-flow
import Checks
import MoveEdit
import Alternatives
namespace Willow
open ArmBlock Laser.Dispatch

def Correct (target : ArmBlock.Words) (allowed : Frame := frame) :=
  ∀ e s, Placed e s →
    e.origin+target.length*4 ≤ 18446744073709551616 ∧
    (∃ pc, Edit.Agrees e s pc (allowance (s.low 1))
      (writes (s.r 0) (s.low 1)) (output (s.low 1)) target allowed) ∧
    (∀ q, (Edit.replay e (writes (s.r 0) (s.low 1))).read q = post e (s.r 0) (s.low 1) q) ∧
    (∀ q, (e.origin ≤ q ∧ q < e.origin+target.length*4) ∨ q = e.output →
      post e (s.r 0) (s.low 1) q = e.read q)

-- Only a same-size replacement inherits the proved image envelope here.
theorem transfer {target : ArmBlock.Words} (size : target.length = words.length)
    (ok : Route.check words target = true) (mask : frame.check target = true) :
    Correct target := by
  intro e s placed
  obtain ⟨original,mem,apart⟩ := clear e s placed
  rw [size]
  exact ⟨placed.image.2,Route.moveEdit original ok mask,mem,apart⟩

theorem rescheduled : Correct replacement := transfer (target := replacement) (by rfl)
  (by decide +kernel) (by decide +kernel)
example : Route.check words wrong = false := by decide +kernel
#print axioms rescheduled

-- A failed search alone would not prove a disagreement. At the limit,
-- the linked mutant publishes failure and makes no edits.
open ArmBlock.Path Checks
example : Placed env (args 65536) ∧ output ((args 65536).low 1) = 0 ∧
    Reaches wrong [] env 0 (args 65536) (fun exit t w =>
      (match exit with | .ret _ => true | _ => false) = true ∧
      t.r 0 = 0 ∧ t.result = some 4294967295 ∧ w = []) := by
  refine ⟨by constructor <;> decide +kernel,by decide +kernel,?_⟩
  apply derive
  repeat' first | apply And.intro | rfl | decide +kernel
end Willow
