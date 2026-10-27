import SInline.RootOrigin

-- @ref LLP 0002.003#118-s4-the-route — retain V2's source stage, joint StatePair and refusal extra while binding them to the actual inline stage continuation.
namespace SInline.RootCheckpoints
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint

 structure Facts (a : EntryInput) (stage : Stages.Stage) (c d : Config) : Prop where
   source : Stages.SourceAt a c stage
   pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)
   live : LiveFrame inlineRoot d
   todo : d.todo = RootCode.stageTasks a stage
   extra : JointStages.Extra stage d

 def To (a : EntryInput) (allowed : Stages.Stage → Prop) (c d : Config) : Prop :=
   ∃ stage, allowed stage ∧ Facts a stage c d

 theorem facts (paired : RootRelation.State o stage c d) : Facts o.af stage c d :=
   ⟨paired.joint.aligned.1,
     ⟨paired.joint.aligned.2.1.memory,paired.joint.aligned.2.1.buffers,
       Projection.root_live d paired.live,paired.joint.aligned.2.1.callers,
       paired.joint.aligned.2.1.reads,paired.joint.aligned.2.1.bufferDistinct⟩,
     paired.live,paired.actualTodo,paired.extra⟩

 theorem state (o : S4Shape.V2.RootJoint.Origin) (facts : Facts o.af stage c d)
    (authority : Authority.Invariant inlineProgram o.av d) : RootRelation.State o stage c d :=
   RootRelation.state o stage c d facts.source facts.pair facts.live facts.todo authority facts.extra

 structure Chunk (a : EntryInput) (c d t u : Config) where
   count : Nat
   positive : 0 < count
   frozen : Steps lexerS3 count c t
   variant : RootPath.Prefix (rootWrites a) d u

#print axioms facts
#print axioms state
end SInline.RootCheckpoints
