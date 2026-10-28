import S6.ScanLine.NumericCallee
import Validator.Showcase.LexerCore.ScanPunctSite
import Validator.Lower.FragmentV1.Simulation.Frames.Setup

/-!
[inferred] Adapt the supplied punctuation joint at its actual prepared frame.
Its existing S3 specification fixes the primitive result and read-only footprint.
-- @ref LLP 0002.003.001#8-the-s6-pilot — conditional punctuation source call.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

theorem punct_callee_body (callees : Callees) (a : EntryInput) (c : Config) (entry : Scope) (left right : BitVec 8)
    (ready : FrameReady LaserFragment.fn_951 c)
    (inputs : Inputs c [("c@5734",.bits .w8 left),("next@5741",.bits .w8 right)])
    (leftRead : machineRead entry.context entry.loans "c" = .ok (Val.nat .u8 left.toNat))
    (rightRead : machineRead entry.context entry.loans "next" = .ok (Val.nat .u8 right.toNat))
    (plain : Plain.ContextOK entry.context) (heap : Joint.Entry.heap c entry) :
    ∃ final, BodyPath fullLayouts fullProgram S6.Pilot.punct.body entry
      (.returned (Val.nat .u32 (punctCode left.toNat right.toNat))) final ∧ final.context.heap = entry.context.heap := by
  let guarded := {c with callers := stoppedCallers c.callers}
  have contract : Joint.Entry.punct a guarded entry := ⟨left,right,inputs,leftRead,rightRead,heap⟩
  have specification : ∃ values t,
      Checked lexerS3 a LaserFragment.fn_951.body guarded .returned values t ∧
      ∃ n, values = [u32 n] ∧ n = punctCode left.toNat right.toNat ∧
        Effect LaserFragment.fn_951 guarded t (fun _ => False) := by
    obtain ⟨mode,values,t,count,segment,post,safe,immutable⟩ :=
      (helper_summaries a).punct guarded left right LaserFragment.fn_951 punct_lookup guarded
        ⟨ready.1,⟨rfl,frame_ready_stopped ready⟩,inputs⟩
    cases mode <;> simp only [Posts.at,returns] at post
    obtain ⟨equal,_,_,effect,_⟩ := post
    exact ⟨values,t,⟨count,segment,safe,immutable⟩,_,equal,rfl,effect⟩
  obtain ⟨n,_,final,_,_,same,_,body,heap⟩ :=
    numeric_callee_spec callees.punct_joint.1 a c entry ready contract rfl rfl plain (by cbv) heap specification
  subst n
  exact ⟨final,body,heap⟩

#print axioms punct_callee_body
end S6.ScanLine
