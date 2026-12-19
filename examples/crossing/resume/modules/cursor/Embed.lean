-- @ref LLP 0050.001.008#checking-both-choices
import ByteAccess
namespace ArmBlock.ByteAccess
open Laser.Portable
set_option maxHeartbeats 1200000

-- Reuse a run at a different index in a single concrete image.
-- Consult the decoder at BOTH positions. Reject any operation for
-- which either the environment's origin or the numeric PC matters.
def relocatable : Op → Bool
  | .act (.adr ..) | .indirect .. => false
  | _ => true

def shifted (k : Nat) : Op → Op
  | .jump j => .jump (k+j)
  | .branch c j => .branch c (k+j)
  | .zero a j => .zero a (k+j)
  | .nonzero a j => .nonzero a (k+j)
  | op => op

def embeds (body image : Words) (k : Nat) : Bool :=
  (List.range body.length).all fun i =>
    match fetch body i with
    | none => false
    | some op => relocatable op && decide (fetch image (k+i) = some (shifted k op))

variable {body image : Words} {k i j : Nat} {s t : State} {e : Env} {op : Op}
  {w : Writes} {x : Nat} {perm : Permission}

theorem atShift (ok : embeds body image k = true) (get : fetch body i = some op) :
    relocatable op = true ∧ fetch image (k+i) = some (shifted k op) := by
  have lt : i < body.length := by
    apply Classical.byContradiction
    intro h
    simp [fetch,List.getElem?_eq_none (Nat.le_of_not_gt h)] at get
  have step := List.all_eq_true.mp ok i (List.mem_range.mpr lt)
  simpa [get] using step

theorem nextShift (stable : relocatable op = true) (go : next e i s op = some (j,t)) :
    next e (k+i) s (shifted k op) = some (k+j,t) := by
  cases op with
  | act a =>
    have eq : exec e (k+i) s a = exec e i s a := by
      cases a <;> first | rfl | contradiction
    simp only [shifted,next,eq] at *
    obtain ⟨u,hu,rel⟩ := Option.map_eq_some_iff.mp go
    cases rel
    rw [hu]; rfl
  | indirect => contradiction
  | _ =>
    simp only [next,Option.some.injEq,Prod.mk.injEq] at go
    all_goals first
      | exact False.elim (by contradiction)
      | rw [← go.1,← go.2]; simp only [shifted,next,apply_ite (k+·)]; try rfl

theorem liftEdits (ok : embeds body image k = true)
    (run : Edit.Runs body e i s w j t) : Edit.Runs image e (k+i) s w (k+j) t := by
  induction run with
  | same => exact .same
  | plain get go _ ih =>
    have step := atShift ok get
    exact .plain step.2 (nextShift step.1 go) ih
  | store get empty addr align fit _ ih =>
    exact .store (atShift ok get).2 empty addr align fit ih
  | storeW get empty addr align fit _ ih =>
    exact .storeW (atShift ok get).2 empty addr align fit ih
  | storeAt get empty addr ne align fit _ ih =>
    exact .storeAt (atShift ok get).2 empty addr ne align fit ih
  | storePost get empty align fit _ ih =>
    exact .storePost (atShift ok get).2 empty align fit ih

theorem liftRun (ok : embeds body image k = true) (run : Run body perm e i s w x t) :
    Run image perm e (k+i) s w x t := by
  induction run with
  | finish done =>
    obtain ⟨empty,d,a,off,j,u,code,out,val,rest,ret,status,answer,post⟩ := done
    exact .finish ⟨empty,d,a,off,k+j,u,(atShift ok code).2,out,val,
      liftEdits ok rest,(atShift ok ret).2,status,answer,post⟩
  | block before _ ih => exact .block (liftEdits ok before) ih
  | read get free addr fit live cell _ ih =>
    exact .read (atShift ok get).2 free addr fit live cell ih

#print axioms liftRun
end ArmBlock.ByteAccess
