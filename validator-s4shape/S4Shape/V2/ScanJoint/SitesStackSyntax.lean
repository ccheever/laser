import S4Shape.V2.Prep.FlowSyntax
import S4Shape.V2.ScanJoint.SitesDetachedCalls

-- @ref LLP 0002.003#118-s4-the-route — track helper-only calls through every nested activation before attaching the real suspended scan continuation.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

structure ClosedStack (allowed : CallSignature → Bool) (c : Config) : Prop where
  current : FlowTasks allowed c.todo
  suspended : ∀ saved ∈ c.callers, FlowTasks allowed saved.rest

def ClosedBodies (p : Program) (allowed : CallSignature → Bool) : Prop :=
  ∀ signature, allowed signature = true → ∀ fn, p.function signature.name = .ok fn →
    FlowTasks allowed [.stmt fn.body]

theorem ClosedStack.next (closed : ClosedBodies p allowed) (inside : ClosedStack allowed c)
    (next : step p c = .next t) : ClosedStack allowed t := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest todo prepared =>
      have valid : FlowTasks allowed (.stmt (.call dst name args site) :: rest) := todo ▸ inside.current
      have tail := flowTasks_call_tail valid
      obtain ⟨_,_,_,fn,lookup,_,_,_,tasks,callers⟩ :=
        Frames.prepareCall_preserves p {c with todo := rest} t dst name args prepared
      refine ⟨?_,?_⟩
      · rw [tasks]
        exact closed ⟨dst,name,args,site⟩ tail.2 fn lookup
      · intro saved member
        rw [callers] at member
        rcases List.mem_cons.mp member with rfl | member
        · exact tail.1
        · exact inside.suspended saved member
    | returned es vs rest todo evaluated returned =>
      obtain ⟨saved,older,callers,_,_,_,frame,tasks,scope⟩ := Frames.returnValues_next _ t vs returned
      refine ⟨?_,?_⟩
      · rw [tasks]
        exact inside.suspended saved (by rw [callers]; simp)
      · intro old member
        rw [scope] at member
        exact inside.suspended old (by rw [callers]; exact List.mem_cons_of_mem _ member)
    | implicit todo void returned => exact False.elim (flowTasks_nonempty inside.current todo)
  · obtain ⟨tasks,todo,valid⟩ := flowTasks_perform inside.current
      (show c.todo = c.todo ++ [] by simp) transfer next
    have scope := (Statements.preserves_frame transfer next).2.1
    exact ⟨by simpa only [todo,List.append_nil] using valid,by simpa only [scope] using inside.suspended⟩

def helperNames : List Name := ["number_overflows","threshold_digit","template_end","at","frame"]
def helperAllowed (signature : CallSignature) : Bool := helperNames.contains signature.name

theorem helper_bodies (p : Program)
    (number : p.function "number_overflows" = .ok LaserFragment.fn_938)
    (threshold : p.function "threshold_digit" = .ok LaserFragment.fn_937)
    (template : p.function "template_end" = .ok LaserFragment.fn_947)
    (atLookup : p.function "at" = .ok LaserFragment.fn_944)
    (frame : p.function "frame" = .ok LaserFragment.fn_946) : ClosedBodies p helperAllowed := by
  intro signature allowed fn lookup
  have named : signature.name = "number_overflows" ∨ signature.name = "threshold_digit" ∨
      signature.name = "template_end" ∨ signature.name = "at" ∨ signature.name = "frame" := by
    simpa [helperAllowed,helperNames,List.contains_iff_mem,List.mem_cons,List.mem_nil_iff] using allowed
  rcases named with named | named | named | named | named
  all_goals rw [named] at lookup
  · rw [number] at lookup; cases lookup; unfold FlowTasks; decide +kernel
  · rw [threshold] at lookup; cases lookup; unfold FlowTasks; decide +kernel
  · rw [template] at lookup; cases lookup; unfold FlowTasks; decide +kernel
  · rw [atLookup] at lookup; cases lookup; unfold FlowTasks; decide +kernel
  · rw [frame] at lookup; cases lookup; unfold FlowTasks; decide +kernel

theorem frozen_helper_bodies : ClosedBodies lexerS3 helperAllowed :=
  helper_bodies lexerS3 rfl rfl rfl rfl rfl

theorem variant_helper_bodies : ClosedBodies shapeProgram helperAllowed :=
  helper_bodies shapeProgram rfl rfl rfl rfl rfl

#print axioms ClosedStack.next
#print axioms frozen_helper_bodies
#print axioms variant_helper_bodies
end S4Shape.V2.ScanJoint.Sites
