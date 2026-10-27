import SInline.RootEntry
import SInline.RootProjection
import S4Shape.V2.RootMemory.SourceInitialization
import S4Shape.V2.RootJoint.JointStages

/-!
[inferred] The relation below contains V2's original joint state, with only a
projection of the enlarged private frame and an explicit continuation map.
Retagging a shadow todo is never counted as an actual target transition.
-- @ref LLP 0002.003#118-s4-the-route — reuse the one root joint relation at the actual inlined stage boundaries.
-/
namespace SInline.RootRelation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.RootMemory
open S4Shape.V2.RootJoint
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

 def shadow (a : EntryInput) (stage : Stages.Stage) (target : Config) : Config :=
   {Projection.config S4Shape.V2.shapeRoot.locals.length target with todo := Stages.variantTasks a stage}

 theorem stage_safe (a : EntryInput) (stage : Stages.Stage) :
    Authority.TodoSafe (Stages.variantTasks a stage) := by
   cases stage <;> simp only [Authority.TodoSafe,Stages.variantTasks,Stages.headTasks,Stages.outerRest,Stages.marker,
     List.mem_cons,List.mem_nil_iff,or_false,forall_eq_or_imp,forall_eq,Authority.TaskSafe] <;> decide +kernel

 theorem shadow_authority (a codeInput : EntryInput) (stage : Stages.Stage) (target : Config)
    (authority : Authority.Invariant inlineProgram a target) (callers : target.callers = []) :
    Authority.Invariant S4Shape.V2.shapeProgram a (shadow codeInput stage target) := by
   refine ⟨?_,stage_safe codeInput stage,?_⟩
   · intro buffer member named
     have actual := authority.1 buffer member named
     simpa only [S4Shape.Callee.BufferAuthority,Program.layout,layouts_eq,S4Shape.V2.layouts_eq,RootPath.regions] using actual
   · change ∀ caller ∈ target.callers, _
     rw [callers]
     simp

 structure State (o : S4Shape.V2.RootJoint.Origin) (stage : Stages.Stage) (frozen target : Config) : Prop where
   joint : S4Shape.V2.RootJoint.State o stage frozen (shadow o.af stage target)
   live : LiveFrame inlineRoot target
   actualTodo : target.todo = RootCode.stageTasks o.af stage
   authority : Authority.Invariant inlineProgram o.av target
   extra : S4Shape.V2.RootJoint.JointStages.Extra stage target

 theorem state (o : S4Shape.V2.RootJoint.Origin) (stage : Stages.Stage) (frozen target : Config)
    (source : Stages.SourceAt o.af frozen stage)
    (pair : Stages.StatePair o.af stage frozen (Projection.config S4Shape.V2.shapeRoot.locals.length target))
    (live : LiveFrame inlineRoot target)
    (todo : target.todo = RootCode.stageTasks o.af stage)
    (authority : Authority.Invariant inlineProgram o.av target)
    (extra : S4Shape.V2.RootJoint.JointStages.Extra stage target) : State o stage frozen target := by
   have pair' : Stages.StatePair o.af stage frozen (shadow o.af stage target) :=
     ⟨pair.memory,pair.buffers,Split.live_todo pair.live _,pair.callers,pair.reads,pair.bufferDistinct⟩
   have aligned : Stages.Aligned o.af stage frozen (shadow o.af stage target) := ⟨source,pair',rfl⟩
   have callers : target.callers = [] := pair.callers
   exact ⟨⟨aligned,shadow_authority o.av o.af stage target authority callers⟩,live,todo,authority,extra⟩

 theorem named_reads (paired : State o stage frozen target) :
    ∀ name ∈ Stages.readNames stage, frozen.frame.read frozen.state name = target.frame.read target.state name := by
   intro name member
   have prior := paired.joint.aligned.2.1.reads name member
   exact prior.trans (Projection.named_read S4Shape.V2.shapeRoot inlineRoot target root_original_locals
     paired.live.shape name (RootProjection.stage_names stage name member))


#print axioms stage_safe
#print axioms state
end SInline.RootRelation
