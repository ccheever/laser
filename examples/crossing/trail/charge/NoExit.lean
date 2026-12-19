-- @ref LLP 0049.017.011#the-experiment-i-stand-behind
import Request
namespace Trail.Feed.Charge
open ArmBlock Laser.Portable
set_option maxHeartbeats 3000000
set_option maxRecDepth 8192

-- A return cannot have a successor. Each ordinary step is functional.
-- Hence two completed executions of the same epilogue agree.
theorem sameReturn {ws e pc s i u} (left : ArmBlock.Runs ws e pc s i u)
    (done : fetch ws i = some .ret) {j v} (right : ArmBlock.Runs ws e pc s j v)
    (last : fetch ws j = some .ret) : u = v := by
  induction left with
  | same =>
    cases right with
    | same => rfl
    | step f move _ =>
      cases Option.some.inj (done.symm.trans f)
      contradiction
  | step f move _ ih =>
    cases right with
    | same =>
      cases Option.some.inj (last.symm.trans f)
      contradiction
    | step g advance rest =>
      cases Option.some.inj (f.symm.trans g)
      cases Option.some.inj (move.symm.trans advance)
      exact ih done rest

-- On the bad-length path the writer sets x6 to all ones just
-- before publication. Trace the real return and disprove the
-- existence of ANY exit certificate for the requested projection.
theorem noDelivery : ¬ ∃ ep : Epilogue, ep.test = selected.test := by
  let x := 18446744073709551615
  let s := invalidArgs.set 6 x
  have observed : Wide.finishWith (fun t => !selected.test x t)
      writer.words x [] invalidEnv badPC s [] = true := by decide +kernel
  obtain ⟨_,_,_,_,_,t,_,_,_,steps,ret,_,_,miss⟩ := (Wide.endOfWith observed).2
  rintro ⟨ep,same⟩
  obtain ⟨_,_,_,_,_,u,_,_,_,run,exit,_,_,claim⟩ :=
    ep.publish (e:=invalidEnv) (s:=s) (pc:=badPC) (x:=x)
      (by decide) rfl rfl rfl (by decide) (.inr rfl)
  have eq := sameReturn (steps.readOnly rfl) ret (run.readOnly rfl) exit
  rw [same,← eq] at claim
  simp [claim] at miss

#print axioms noDelivery
end Trail.Feed.Charge
