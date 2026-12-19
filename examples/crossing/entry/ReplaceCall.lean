-- @ref LLP 0049.017.010.004#replacing-a-called-procedure
import Calls
import SameEffects
namespace ArmBlock.Link
open Laser.Portable Values
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

-- Use only the observable effects and status of the old execution.
-- A continuation must separately account for the new frame, including
-- any live arguments, the return link and the actual branch target.
theorem Leaf.replace {area : Area} {a b : LinkedEntry} {s t : Cpu}
    {log : Writes} (old : Leaf area a s t log) (cert : Certifies a.words b.words)
    (allowed : b.frame.check b.words = true) :
    ∃ v, Leaf area b s (s.back v t.mem) log ∧ v.r 0 = t.regs.r 0 ∧ b.frame.kept s.regs v := by
  obtain ⟨_,ok,enter⟩ := cert
  cases old with
  | @narrow e x k u _ access live path done value =>
    obtain ⟨_,_,steps,finish,data⟩ :=
      ret ok (Edit.pureRun path) (enter s.regs) done (by simp [Away]) b.origin
    exact ⟨_,.narrow (e:={e with origin := b.origin}) rfl access live
      (steps.readOnly rfl) finish (data.1.symm.trans value),data.2.symm,Edit.preserved allowed steps⟩
  | @wide e w x pc t d b₀ off k u _ access editsLive lo hi slot path nil f addr val tail done value =>
    obtain ⟨_,_,steps,related⟩ := edits ok path (enter s.regs) (away (by decide) slot) b.origin
    obtain ⟨q,y,lead,pair⟩ := expose ok related
    unfold Agree at pair
    rw [f,observe] at pair
    cases op : observe q y (fetch b.words q) <;> rw [op] at pair <;> try contradiction
    obtain ⟨rfl,res,whereAt,out,after⟩ := pair
    subst x
    obtain ⟨_,v,rest,finish,data⟩ := ret ok tail after done (by simp [Away]) b.origin
    have before := steps.thenRun (lead.runs (e:=Edit.replay {e with origin := b.origin} log))
    rw [List.append_nil] at before
    refine ⟨v,.wide (e:={e with origin := b.origin}) rfl access editsLive lo hi slot before
      ?_ (identified op rfl) (whereAt.symm.trans addr) out.symm rest finish
      (data.1.symm.trans value),data.2.symm,?_⟩
    · exact res.symm.trans nil
    · have final := Edit.preserved allowed rest
      exact (Edit.preserved allowed before).chain final

#print axioms Leaf.replace
end ArmBlock.Link
