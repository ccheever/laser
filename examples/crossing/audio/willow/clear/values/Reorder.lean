-- @ref LLP 0049.017.010.003#following-values-across-register-choices
import Change
import CarryValues
import ValueEdit
import Reordered
namespace Willow
open ArmBlock ArmBlock.Values Laser.Dispatch
set_option maxHeartbeats 4000000
set_option maxRecDepth 8192

-- The caller in this trial permits this specific alternative clobber
-- list. A caller relying on the original list must reject the new body.
def scratch : Frame := ⟨[0,1,9].contains,[4].contains,true⟩
-- Keep this caller within an explicit subset of volatile registers.
def ForCaller (target : ArmBlock.Words) (permitted : Frame) :=
  (∀ n, permitted.scalar n → n < 18) ∧
  (∀ n, permitted.vector n → n < 8) ∧ Correct target permitted

example : frame.check changed = false := by decide +kernel

theorem schedule : Certifies words changed := by
  carry_values (loop 7 7 [(0,0),(1,1),(2,2),(3,9),(30,30)] [(0,4)] []) within 40

theorem allocated : ForCaller changed scratch := by
  refine ⟨by simp [scratch],by simp [scratch],?_⟩
  have same : changed.length = words.length := by rfl
  intro e s placed
  obtain ⟨old,mem,apart⟩ := clear e s placed
  rw [same]
  exact ⟨placed.image.2,Values.replace old schedule (by decide +kernel),mem,apart⟩

-- At the second tile a 96-byte stride would overwrite part of the first.
-- Check the concrete back edge in the model. Never execute this image.
open ArmBlock.Path Checks
def tile := ((args 64).set 9 0).vec 4 ⟨0,0,0,0⟩
def stride (n : Nat) : Post := fun exit s _ =>
  exit = .cut 7 ∧ s.r 0 = 4100+n ∧ s.r 1 = 32

example : Reaches changed [7] env 7 tile (stride 128) := by
  apply derive
  repeat' first | apply And.intro | rfl | decide +kernel

example : Reaches shortStride [7] env 7 tile (stride 96) := by
  apply derive
  repeat' first | apply And.intro | rfl | decide +kernel

-- At a legal loop head the bad image fails the exact obligations
-- used by schedule. This is a refutation for this interface and fuel.
def beforeTile := ((args 64).set 3 0).vec 0 ⟨0,0,0,0⟩
def boundary := loop 7 7 [(0,0),(1,1),(2,2),(3,9),(30,30)] [(0,4)] []

example : boundary.holds 7 beforeTile 7 tile := by
  simp [boundary,loop,beforeTile,tile,State.set,State.vec]

example : ¬ Values.start words shortStride boundary 40 false 7 beforeTile 7 tile := by
  unfold boundary
  value_path
  simp [beforeTile,tile,args,State.vec,State.set,W,X]

-- From a placed caller, compare the first edit of the second tile.
-- Both publications still report success.
def secondTile (address : Nat) : Post := fun _ t w =>
  t.result = some 0 ∧ w[32]? = some (address,0)

example : Placed env (args 64) := by constructor <;> decide +kernel

example : Reaches changed [] env 0 (args 64) (secondTile 4228) := by
  apply Path.sound (post := secondTile 4228) (acc := []) (fuel := 32) (entered := false)
  repeat' first | apply And.intro | rfl | decide +kernel

example : Reaches shortStride [] env 0 (args 64) (secondTile 4196) := by
  apply Path.sound (post := secondTile 4196) (acc := []) (fuel := 32) (entered := false)
  repeat' first | apply And.intro | rfl | decide +kernel

#print axioms allocated
end Willow
