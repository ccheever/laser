-- @ref LLP 0049.003#revision — bad words exist only here.
namespace Refusals
open Laser.Values Block Arm
set_option maxRecDepth 8000
set_option maxHeartbeats 5000000

def refused (q : Problem) := ∀ map spans, ¬ Evidence Direct.trial q map spans

theorem impossible (q : Problem) (bad : ¬ Claim q .all) : refused q := by
  intro map spans e
  have base : Direct.AllInputs := Pairs.prove false Proof.first (by decide +kernel)
  have t : ClaimWhere q (inputs Direct.trial.modes .all) := transfer base e
  rw [e.modes] at t
  exact bad t

theorem history : refused (Wrong.swapped 12 13) := impossible _ Wrong.wrongOrder
theorem producer : refused Wrong.move := impossible _ Wrong.wrongMove
theorem flags : refused (Wrong.swapped 14 15) := impossible _ Wrong.wrongFlags
theorem output : refused {Direct.trial with output := 9} := impossible _ Wrong.wrongOutput
theorem read : refused AccessTest.early := impossible _ AccessTest.noClaim

-- Also vary the incoming flags and the unspecified upper count bits.
def probe (p : Problem) (len : Nat) (flag : Bool) (upper : Word) :=
  let a : Args := fun i => if i = 0 then ⟨0,len,0⟩ else ⟨8,1,0⟩
  let h := Refute.mem 1
  let acc := allowed p.modes a
  let code := image p
  (Refute.project (p.source ⟨a,fun i => (a i).value,h⟩),
    Refute.run code acc p.output (budget p.modes a) (.target 0)
      (initial p a h (fun _ => upper) flag))

theorem fails (q : Problem) (n : Nat) (size : n ≤ 1) (flag : Bool) (upper : Word)
    (different : (probe q n flag upper).1 ≠ (probe q n flag upper).2) :
    refused q := by
  apply impossible
  rintro ⟨_,code,h,body⟩
  let a : Args := fun i => if i = 0 then ⟨0,n,0⟩ else ⟨8,1,0⟩
  have ok : inputs q.modes .all a := by
    constructor
    · intro i _
      unfold a
      split <;> simp [Arg.valid,Arg.addr] <;> omega
    · simp
  have same := Refute.projects _ _ _ _ _ _ _
    (body a ok (Refute.mem 1) (fun _ => upper) flag)
  apply different
  unfold probe image
  rw [h]
  exact same.symm

-- Test an incoming condition instead of the zero count.
theorem stale : refused (Wrong.change 4 0x540001a0) :=
  fails _ 1 (by decide) true 0 (by decide +kernel)
-- Keep X2 unchanged instead of narrowing it to W2.
theorem upper : refused (Wrong.change 2 0xaa0203e2) :=
  fails _ 0 (by decide) false (word (2^32)) (by decide +kernel)
-- Restore an unsaved link just before the empty return. X4 already
-- contains the correct status. Only the return link is lost.
theorem link : refused (Wrong.change 17 0xaa1103fe) :=
  fails _ 0 (by decide) false 1 (by decide +kernel)

example : probe (Wrong.change 17 0xaa1103fe) 0 false 1 = (some (1,[]),none) ∧
    probe (Wrong.change 17 0xaa0403e4) 0 false 1 = (some (1,[]),some (1,[])) := by
  constructor <;> rfl

-- These negate specific proof hints, not the programs.
example : ¬ checks [.ret] [.ret] [⟨0,0,0,0,[]⟩] [] 0 0 :=
  fun ok => Nat.lt_irrefl 0 (ok _ (.head _)).1
example : ¬ checks [.ret] [.mov 1 0,.ret] [⟨0,0,1,2,[]⟩] [] 0 0 :=
  fun ok => (by decide : ¬ 2 ≤ 1) (ok _ (.head _)).2.1

def empty : State := ⟨fun _ => 0, Refute.mem 1,false,.outside,.unknown,True⟩

-- A branch can take the missing edge even with agreeing registers.
example : ¬ checks [.cbz 0 2,.ret,.ret] [.cbz 0 2,.ret,.ret]
    [⟨0,0,1,1,[]⟩,⟨1,1,1,1,[]⟩] [(0,0)] 0 0 := by
  intro ok
  have bad := (ok _ (.head _)).2.2 (fun _ _ => True) empty empty (by simp [agree,empty])
  simp [run,step,empty,next] at bad

example : ¬ checks [.ret] [.ret] [⟨0,0,2,2,[]⟩] [] 0 0 := by
  intro ok
  have bad := (ok _ (.head _)).2.2 (fun _ _ => True) empty empty (by simp [agree,empty])
  simp [run,step,empty,next] at bad

-- Dropping a live branch operand is also unsound, even when
-- the programs, cut addresses and lengths agree exactly.
def cuts : List Span := [⟨0,0,1,1,[0]⟩,⟨1,1,1,1,[]⟩,⟨2,2,1,1,[]⟩]
def fork : List Op := [.cbz 0 2,.ret,.ret]

example : ¬ checks fork fork cuts [(0,0)] 0 0 := by
  intro ok
  have bad := (ok _ (.head _)).2.2 (fun _ _ => True) empty (empty.set 0 1)
    (by simp [agree,Span.live,empty,State.set])
  simp [fork,run,step,empty,State.set,put,next,cuts] at bad

-- Positive control. RET implicitly reads the result. There is no
-- other instruction from which to infer a live input in this example.
def bare : Problem := ⟨[.scalar],[(0,.value 0)],0,[0xd65f03c0],K.ret (K.var 0)⟩
def moved : Problem := ⟨[.scalar],[(1,.value 0)],1,[0xd65f03c0],K.ret (K.var 0)⟩
def mapOut : Pins := [(0,1)]
example : Evidence bare moved (bindings bare mapOut)
    (propose (image bare) (image moved) bare.output) := by
  check_blocks bare moved mapOut

-- Test simulation only, with no claim of a valid source for this load.
-- A removed load needs no new permission. The converse fails for
-- a predicate denying reads, independent of cost and of the result.
def extra : Problem :=
  ⟨[.scalar],[(0,.value 0)],0,[0xf9400005,0xd65f03c0],K.ret (K.var 0)⟩
example : Evidence extra moved (bindings extra mapOut)
    (propose (image extra) (image moved) extra.output) := by
  check_blocks extra moved mapOut

example : ¬ checks [.mov 5 0,.ret] [.load 5 0 false,.ret]
    [⟨0,0,2,2,[]⟩] [(0,0)] 0 0 := by
  intro ok
  have bad := (ok _ (.head _)).2.2 (fun _ _ => False) empty empty (by simp [agree,empty])
  simp [run,step,State.set,empty,next] at bad

-- The last read is permitted. It must not erase a prior denial.
example : ¬ checks [.mov 5 0,.load 5 1 false,.ret]
    [.load 5 0 false,.load 5 1 false,.ret] [⟨0,0,3,3,[]⟩] [(0,0),(1,1)] 0 0 := by
  intro ok
  let v := empty.set 1 8
  have bad := (ok _ (.head _)).2.2 (fun _ addr => addr = 8) v v (by simp [agree,Span.live,v,empty,State.set])
  simp [run,step,v,empty,next,State.set,put] at bad

-- Entering an internal call with a live link is not a valid cut.
example : ¬ checks [.call 1,.ret] [.call 1,.ret]
    [⟨0,0,1,1,[]⟩,⟨1,1,1,1,[]⟩] [] 0 0 := by
  intro ok
  have bad := (ok _ (.head _)).2.2 (fun _ _ => True) empty empty (by simp [agree,empty])
  simp [run,step,empty,next,agree] at bad

-- No reliance on equal saved links or initial flags.
example : ¬ checks [.restore,.ret] [.restore,.ret] [⟨0,0,2,2,[]⟩] [] 0 0 := by
  intro ok
  have bad := (ok _ (.head _)).2.2 (fun _ _ => True) {empty with saved := .outside} empty
    (by simp [agree,empty])
  simp [run,step,empty,next] at bad

def branch : List Op := [.cond true 2,.ret,.ret]
example : ¬ checks branch branch cuts [] 0 0 := by
  intro ok
  have bad := (ok _ (.head _)).2.2 (fun _ _ => True) {empty with z := true} empty
    (by simp [agree,empty])
  simp [branch,run,step,empty,next,cuts] at bad

example : ¬ assigns bare moved [(0,0)] := by
  intro ok
  obtain ⟨y,h⟩ := ok (fun _ => ⟨0,0,1⟩) (Refute.mem 0) (fun _ => 0) false
  simp [initial,bare,moved,agree,load,put] at h

example : refused {Direct.trial with output := 30} :=
  fun _ _ e => Bool.false_ne_true (Wrong.noDup.2.2.symm.trans e.registers)

example : ∀ pins plan, ¬ Evidence bare {bare with modes := [.read]} pins plan :=
  fun _ _ e => (by decide : [Mode.scalar] ≠ [.read]) e.modes

example : ∀ pins plan, ¬ Evidence bare {bare with source := K.ret (K.lit 0)} pins plan := by
  intro _ _ e
  have eq := congrFun e.same ⟨fun _ => ⟨0,0,0⟩, fun _ => 1, Refute.mem 0⟩
  simp [bare,K.ret,K.var,K.lit,word] at eq

end Refusals
