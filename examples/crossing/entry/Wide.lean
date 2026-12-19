-- @ref LLP 0049.019.005#endpoints-and-a-concrete-execution
import Trace
namespace ArmBlock.Wide
open Laser.Portable Laser.Dispatch

-- The output event writes two cells of a separate eight-byte ABI
-- slot. Neither cell belongs to the edit log of the K function.
def publish (e : Env) (x : Nat) :=
  Edit.replay e (Edit.pairW e.output x (x / 4294967296))

def End (ws : ArmBlock.Words) (e : Env) (pc : Nat) (s : State) (x : Nat)
    (post : State → Prop := fun _ => True) : Prop :=
  s.result = none ∧
  ∃ d a off k t, fetch ws pc = some (.output64 d a off) ∧
    off.get s (s.r a) = e.output ∧ X (s.r d) = x ∧
    Edit.Runs ws (publish e x) (pc+1) {s with result := some x} [] k t ∧
    fetch ws k = some .ret ∧ t.r 0 = 0 ∧ t.result = some x ∧ post t

def returned (ws : ArmBlock.Words) (x : Nat) : Trace.Test :=
  fun _ k t w => decide (w = [] ∧ fetch ws k = some .ret ∧ t.r 0 = 0 ∧ t.result = some x)

-- @ref LLP 0049.019.005#first-eligible-visit
def publication : Trace.Cut := fun _ op => match op with
  | .output64 .. => true
  | _ => false
def exit : Trace.Cut := fun _ op => decide (op = .ret)

-- @ref LLP 0049.019.006#cross-the-slot — test caller facts in the
-- actual state at RET, after all epilogue instructions.
def finishWith (post : State → Bool) (ws : ArmBlock.Words) (x : Nat) (log : Writes) : Trace.Test :=
  fun e pc s w =>
    match fetch ws pc with
    | some (.output64 d a off) =>
      decide (w = log ∧ s.result = none ∧ off.get s (s.r a) = e.output ∧ X (s.r d) = x) &&
      Trace.seek ws exit (fun m k t v => returned ws x m k t v && post t) (ws.length+1) true
        (publish e x) (pc+1) {s with result := some x} []
    | _ => false

-- The limits bound proof search only. An immediately following RET
-- needs no epilogue step. A second output or any edit there fails.
def checkWith (post : State → Bool) (ws : ArmBlock.Words) (x : Nat) (log : Writes) :=
  Trace.seek ws publication (finishWith post ws x log) (4*ws.length+1) true

theorem endOfWith {post ws x log e pc s w}
    (h : finishWith post ws x log e pc s w = true) : w = log ∧ End ws e pc s x (fun t => post t = true) := by
  unfold finishWith at h
  split at h
  · rename_i d a off f
    rw [Bool.and_eq_true,decide_eq_true_eq] at h
    obtain ⟨⟨same,empty,out,val⟩,tail⟩ := h
    obtain ⟨k,t,v,steps,last⟩ := Trace.sound tail
    simp only [Bool.and_eq_true,returned,List.nil_append,decide_eq_true_eq] at last
    obtain ⟨⟨rfl,ret,status,res⟩,extra⟩ := last
    exact ⟨same,empty,d,a,off,k,t,f,out,val,steps.run,ret,status,res,extra⟩
  · contradiction


abbrev finish := finishWith (fun _ => true)
abbrev check := checkWith (fun _ => true)
theorem endOf {ws x log e pc s w}
    (h : finish ws x log e pc s w = true) : w = log ∧ End ws e pc s x := by
  obtain ⟨eq,clear,d,a,off,k,u,f,addr,val,last,ret,status,res,_⟩ := endOfWith h
  exact ⟨eq,clear,d,a,off,k,u,f,addr,val,last,ret,status,res,trivial⟩

section BoundImage
def frame : Frame := ⟨gpr.contains,simd.contains,nzcv⟩
end BoundImage

-- @ref LLP 0049.019.006#cross-the-slot
section
variable (body : Definition) (words : ArmBlock.Words) (frame : Frame) (post : State → Prop)

def Matches (e : Env) (s : State) (budget : Nat) (w : Writes) (x : Nat) :=
  body.wideResult = true ∧ s.result = none ∧ s.r (output body.params) = e.output ∧
  Edit.SlotFor 8 e w ∧ frame.check words = true ∧
  (∀ extra, run e.read (budget+extra) (initial s.r body.params 0) body.body =
    prependWrites w (.value x)) ∧
  Returns e.read (initial s.r body.params 0) body.body x (Edit.replay e w).read ∧
  ∃ pc t, Edit.Runs words e 0 s w pc t ∧ End words (Edit.replay e w) pc t x (fun u => frame.kept s u ∧ post u)

theorem connect {e s budget w x}
    (wide : body.wideResult = true) (empty : s.result = none)
    (out : s.r (output body.params) = e.output) (safe : Edit.SlotFor 8 e w)
    (check : frame.check words = true)
    (source : run e.read budget (initial s.r body.params 0) body.body = prependWrites w (.value x))
    (machine : ∃ pc t, Edit.Runs words e 0 s w pc t ∧ End words (Edit.replay e w) pc t x post) :
    Matches body words frame post e s budget w x := by
  have complete (log : Writes) :
      (prependWrites log (.value x)).complete = true ∧
      (prependWrites log (.value x)).answer = some x := by
    induction log with
    | nil => exact ⟨rfl,rfl⟩
    | cons p _ ih => cases p; exact ih
  have returns := returns_of_run (congrArg Outcome.answer source |>.trans (complete w).2)
  rw [source,Edit.replay_result] at returns
  refine ⟨wide,empty,out,safe,check,fun extra =>
    (stable (by rw [source]; exact (complete w).1) extra).trans source,returns,?_⟩
  obtain ⟨pc,t,run,clear,d,a,off,k,u,f,addr,val,last,ret,status,res,extra⟩ := machine
  have publishKept : frame.kept t {t with result := some x} :=
    ⟨fun _ _ => rfl,fun _ _ => rfl,fun _ => rfl⟩
  exact ⟨pc,t,run,clear,d,a,off,k,u,f,addr,val,last,ret,status,res,
    ((Edit.preserved check run).chain publishKept).chain (Edit.preserved check last),extra⟩

end

theorem executedWith {ws post e s x log}
    (ok : checkWith post ws x log e 0 s [] = true) :
    ∃ pc t, Edit.Runs ws e 0 s log pc t ∧ End ws (Edit.replay e log) pc t x (fun u => post u = true) := by
  obtain ⟨pc,t,w,run,done⟩ := Trace.sound ok
  obtain ⟨eq,last⟩ := endOfWith done
  rw [List.nil_append] at eq
  subst w
  exact ⟨pc,t,run.run,last⟩

section BoundImage
theorem executed {e s x log}
    (ok : check words x log e 0 s [] = true) :
    ∃ pc t, Edit.Runs words e 0 s log pc t ∧ End words (Edit.replay e log) pc t x := by
  obtain ⟨pc,t,w,run,done⟩ := Trace.sound ok
  obtain ⟨eq,last⟩ := endOf done
  rw [List.nil_append] at eq
  subst w
  exact ⟨pc,t,run.run,last⟩
end BoundImage
end ArmBlock.Wide
